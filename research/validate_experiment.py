#!/usr/bin/env python3
"""Dependency-free structural and lifecycle checks for ECI experiment packets."""
import json
import math
import re
import sys
from pathlib import Path

HASH_RE = re.compile(r"^[0-9a-f]{64}$")
ID_RE = re.compile(r"^[a-z0-9][a-z0-9-]{2,62}$")
HANDLE_RE = re.compile(r"^[A-Za-z0-9_.-]{1,64}$")
STATUSES = {"proposal", "preregistered", "completed", "independently_reproduced", "accepted", "rejected"}
REVIEW_STATUSES = {"not_started", "pending", "replicated", "rejected"}


def validate(packet):
    errors = []
    required = {
        "schema_version", "id", "title", "status", "authors", "research_question",
        "hypothesis", "method", "baseline", "dataset", "seed", "metrics",
        "acceptance_rule", "result", "independent_review", "limitations",
    }
    if not isinstance(packet, dict):
        return ["root must be a JSON object"]
    missing = required - set(packet)
    extra = set(packet) - required
    if missing:
        errors.append("missing fields: " + ", ".join(sorted(missing)))
    if extra:
        errors.append("unknown fields: " + ", ".join(sorted(extra)))
    if packet.get("schema_version") != "eci-research-experiment-v1":
        errors.append("schema_version must be eci-research-experiment-v1")
    if not isinstance(packet.get("id"), str) or not ID_RE.fullmatch(packet.get("id", "")):
        errors.append("id must be 3-63 lowercase letters, digits, or hyphens")
    status = packet.get("status")
    if not isinstance(status, str) or status not in STATUSES:
        errors.append("status must be one of: " + ", ".join(sorted(STATUSES)))
        status = None
    minimum_lengths = {
        "title": 8,
        "research_question": 12,
        "hypothesis": 12,
        "method": 20,
        "baseline": 5,
        "acceptance_rule": 12,
    }
    for field, minimum in minimum_lengths.items():
        if not isinstance(packet.get(field), str) or len(packet[field].strip()) < minimum:
            errors.append(f"{field} must contain at least {minimum} non-space characters")
    if not isinstance(packet.get("authors"), list) or not packet["authors"]:
        errors.append("authors must contain at least one public handle")
    else:
        for index, author in enumerate(packet["authors"]):
            if not isinstance(author, dict) or set(author) != {"handle", "role"}:
                errors.append(f"authors[{index}] needs only handle and role")
                continue
            if not isinstance(author.get("handle"), str) or not HANDLE_RE.fullmatch(author["handle"]):
                errors.append(f"authors[{index}].handle must be 1-64 letters, digits, dot, underscore, or hyphen")
            if not isinstance(author.get("role"), str) or len(author["role"].strip()) < 2:
                errors.append(f"authors[{index}].role must contain at least 2 non-space characters")
    dataset = packet.get("dataset")
    if not isinstance(dataset, dict):
        errors.append("dataset must be an object")
    else:
        if set(dataset) != {"id", "visibility", "sha256", "source"}:
            errors.append("dataset needs exactly id, visibility, sha256, source")
        if not isinstance(dataset.get("visibility"), str) or dataset["visibility"] not in {"synthetic", "public"}:
            errors.append("dataset visibility must be synthetic or public; private data is not accepted")
        if not isinstance(dataset.get("id"), str) or len(dataset["id"].strip()) < 3:
            errors.append("dataset.id must contain at least 3 non-space characters")
        if not isinstance(dataset.get("source"), str) or len(dataset["source"].strip()) < 3:
            errors.append("dataset.source must contain at least 3 non-space characters")
        digest = dataset.get("sha256")
        if digest is not None and (not isinstance(digest, str) or not HASH_RE.fullmatch(digest)):
            errors.append("dataset.sha256 must be null or a lowercase 64-character SHA-256")
        if status in {"preregistered", "completed", "independently_reproduced", "accepted", "rejected"} and not digest:
            errors.append("dataset.sha256 must be pinned before preregistration")
    if not isinstance(packet.get("seed"), int) or isinstance(packet.get("seed"), bool) or packet["seed"] < 0:
        errors.append("seed must be a non-negative integer")
    metrics = packet.get("metrics")
    if not isinstance(metrics, list) or not metrics:
        errors.append("metrics must contain at least one measurement")
    else:
        if sum(1 for metric in metrics if isinstance(metric, dict) and metric.get("primary") is True) != 1:
            errors.append("metrics must mark exactly one primary metric")
        for index, metric in enumerate(metrics):
            if not isinstance(metric, dict) or set(metric) != {"name", "unit", "direction", "primary"}:
                errors.append(f"metrics[{index}] needs name, unit, direction, primary")
                continue
            if not isinstance(metric.get("direction"), str) or metric["direction"] not in {"higher-is-better", "lower-is-better", "target-is-best"}:
                errors.append(f"metrics[{index}].direction is unsupported")
            if not isinstance(metric.get("name"), str) or len(metric["name"].strip()) < 2:
                errors.append(f"metrics[{index}].name must contain at least 2 non-space characters")
            if not isinstance(metric.get("unit"), str) or not metric["unit"].strip():
                errors.append(f"metrics[{index}].unit must be non-empty")
            if not isinstance(metric.get("primary"), bool):
                errors.append(f"metrics[{index}].primary must be boolean")
    result = packet.get("result")
    review = packet.get("independent_review")
    if not isinstance(review, dict) or set(review) != {"status", "reviewer", "receipt_sha256"}:
        errors.append("independent_review needs status, reviewer, receipt_sha256")
        review = {}
    elif not isinstance(review.get("status"), str) or review["status"] not in REVIEW_STATUSES:
        errors.append("independent_review.status is unsupported")
    if status in {"proposal", "preregistered"} and result is not None:
        errors.append("proposal and preregistered packets must not contain results")
    if status in {"completed", "independently_reproduced", "accepted", "rejected"}:
        if not isinstance(result, dict) or set(result) - {"artifact_sha256", "metrics", "notes"}:
            errors.append("completed packet needs result.artifact_sha256 and result.metrics")
        elif not HASH_RE.fullmatch(str(result.get("artifact_sha256", ""))) or not isinstance(result.get("metrics"), dict) or not result["metrics"]:
            errors.append("result needs a lowercase artifact SHA-256 and at least one metric")
        elif not all(isinstance(value, (int, float)) and not isinstance(value, bool) and math.isfinite(value) for value in result["metrics"].values()):
            errors.append("result metric values must be finite numbers")
        elif "notes" in result and not isinstance(result["notes"], str):
            errors.append("result.notes must be a string")
    if status in {"independently_reproduced", "accepted"}:
        if review.get("status") != "replicated" or not isinstance(review.get("reviewer"), str) or not review["reviewer"].strip():
            errors.append("independent status requires a named reviewer and replicated status")
        elif isinstance(packet.get("authors"), list) and review["reviewer"] in {
            author.get("handle") for author in packet["authors"] if isinstance(author, dict)
        }:
            errors.append("independent reviewer must not be one of the listed authors")
        if not HASH_RE.fullmatch(str(review.get("receipt_sha256", ""))):
            errors.append("independent status requires a lowercase receipt SHA-256")
    if not isinstance(packet.get("limitations"), list) or not packet["limitations"] or not all(isinstance(item, str) and len(item.strip()) >= 8 for item in packet["limitations"]):
        errors.append("limitations must contain at least one statement with 8 or more non-space characters")
    return errors


def main():
    if len(sys.argv) != 2:
        print("usage: py -X utf8 research/validate_experiment.py <experiment.json>", file=sys.stderr)
        return 2
    path = Path(sys.argv[1])
    try:
        packet = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        print(json.dumps({"valid": False, "error": str(error)}, ensure_ascii=False))
        return 1
    errors = validate(packet)
    print(json.dumps({
        "valid": not errors,
        "id": packet.get("id") if isinstance(packet, dict) else None,
        "status": packet.get("status") if isinstance(packet, dict) else None,
        "errors": errors,
        "scope": "structural and lifecycle checks only; not scientific or identity verification",
    }, ensure_ascii=False, indent=2))
    return 0 if not errors else 1


if __name__ == "__main__":
    raise SystemExit(main())
