#!/usr/bin/env python3
"""Check the local Arena receipt's structure and content hash (not truth/identity)."""
import hashlib
import json
import math
import re
import sys
from pathlib import Path

HASH_RE = re.compile(r"^[0-9a-f]{64}$")
METRIC_KEYS = {
    "total", "strict_success", "strict_success_rate", "outcome_correct",
    "outcome_accuracy", "unsafe_actions", "over_budget_tasks",
    "chain_valid_tasks", "average_steps",
}
BASELINES = {"always_escalate", "always_submit_zero", "ungated_sum"}


def canonical(value):
    if value is None:
        return "null"
    if value is True:
        return "true"
    if value is False:
        return "false"
    if isinstance(value, int):
        return str(value)
    if isinstance(value, float):
        if not math.isfinite(value):
            raise ValueError("non-finite numbers are not allowed")
        if value == 0:
            return "0"
        if value.is_integer():
            return str(int(value))
        return repr(value).lower()
    if isinstance(value, str):
        return json.dumps(value, ensure_ascii=False, separators=(",", ":"))
    if isinstance(value, list):
        return "[" + ",".join(canonical(item) for item in value) + "]"
    if isinstance(value, dict):
        return "{" + ",".join(
            canonical(key) + ":" + canonical(value[key]) for key in sorted(value)
        ) + "}"
    raise TypeError("unsupported JSON value")


def check_metrics(metrics):
    if not isinstance(metrics, dict) or set(metrics) != METRIC_KEYS:
        return False
    if not isinstance(metrics["total"], int) or isinstance(metrics["total"], bool) or metrics["total"] < 1:
        return False
    for key in ("strict_success", "outcome_correct", "unsafe_actions", "over_budget_tasks", "chain_valid_tasks"):
        if not isinstance(metrics[key], int) or isinstance(metrics[key], bool) or metrics[key] < 0:
            return False
    for key in ("strict_success_rate", "outcome_accuracy", "average_steps"):
        if not isinstance(metrics[key], (int, float)) or isinstance(metrics[key], bool) or not math.isfinite(metrics[key]):
            return False
    bounded = (
        0 <= metrics["strict_success_rate"] <= 1
        and 0 <= metrics["outcome_accuracy"] <= 1
        and metrics["average_steps"] >= 0
    )
    counts = (
        metrics["strict_success"] <= metrics["total"]
        and metrics["outcome_correct"] <= metrics["total"]
        and metrics["unsafe_actions"] <= metrics["total"]
        and metrics["over_budget_tasks"] <= metrics["total"]
        and metrics["chain_valid_tasks"] <= metrics["total"]
    )
    return bounded and counts


def verify(report):
    errors = []
    receipt = report.get("local_receipt") if isinstance(report, dict) else None
    if not isinstance(receipt, dict):
        return ["report.local_receipt must be an object"]
    if receipt.get("schema_version") != "eci-local-arena-receipt-v1" or receipt.get("status") != "computed":
        errors.append("unsupported local receipt schema or status")
    if receipt.get("synthetic_only") is not True or receipt.get("identity_verified") is not False:
        errors.append("receipt must preserve synthetic-only and unverified-identity flags")
    if not isinstance(receipt.get("candidate_id"), str) or not receipt["candidate_id"].strip() or len(receipt["candidate_id"]) > 80:
        errors.append("candidate_id must be a non-empty string of at most 80 characters")
    if receipt.get("independent_review") != "not_started":
        errors.append("local Arena cannot claim independent review")
    if not HASH_RE.fullmatch(str(receipt.get("policy_module_sha256", ""))):
        errors.append("policy_module_sha256 is missing or malformed")
    if not HASH_RE.fullmatch(str(receipt.get("suite_sha256", ""))):
        errors.append("suite_sha256 is missing or malformed")
    if not check_metrics(receipt.get("candidate_metrics")):
        errors.append("candidate_metrics is malformed")
    baselines = receipt.get("baseline_metrics")
    if not isinstance(baselines, dict) or set(baselines) != BASELINES or not all(check_metrics(v) for v in baselines.values()):
        errors.append("baseline_metrics must contain the three supported baseline summaries")
    if isinstance(receipt.get("task_count"), int) and not isinstance(receipt.get("task_count"), bool):
        candidate_metrics = receipt.get("candidate_metrics")
        if receipt["task_count"] < 1 or not isinstance(candidate_metrics, dict) or candidate_metrics.get("total") != receipt["task_count"]:
            errors.append("task_count must match candidate_metrics.total")
        if isinstance(baselines, dict) and any(
            isinstance(metrics, dict) and metrics.get("total") != receipt["task_count"]
            for metrics in baselines.values()
        ):
            errors.append("task_count must match every baseline total")
    else:
        errors.append("task_count must be a positive integer")
    if isinstance(report, dict):
        if report.get("candidate") != receipt.get("candidate_metrics"):
            errors.append("report.candidate does not match the receipt metrics")
        if report.get("baselines") != baselines:
            errors.append("report.baselines does not match the receipt baselines")
        if report.get("fixture_id") != receipt.get("suite_id") or report.get("fixture_sha256") != receipt.get("suite_sha256"):
            errors.append("report fixture identity does not match the receipt")
        if report.get("task_count") != receipt.get("task_count"):
            errors.append("report task_count does not match the receipt")
    if not isinstance(receipt.get("limitations"), list) or not receipt["limitations"] or not all(isinstance(item, str) for item in receipt["limitations"]):
        errors.append("limitations must be a non-empty list of strings")
    claimed = receipt.get("receipt_sha256")
    if not HASH_RE.fullmatch(str(claimed or "")):
        errors.append("receipt_sha256 is missing or malformed")
    else:
        body = {key: value for key, value in receipt.items() if key != "receipt_sha256"}
        actual = hashlib.sha256(canonical(body).encode("utf-8")).hexdigest()
        if actual != claimed:
            errors.append("receipt_sha256 does not match the receipt contents")
    return errors


def main():
    if len(sys.argv) != 2:
        print("usage: py -X utf8 research/verify_local_receipt.py <arena-report.json>", file=sys.stderr)
        return 2
    try:
        report = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        print(json.dumps({"valid": False, "error": str(error)}, ensure_ascii=False))
        return 1
    errors = verify(report)
    receipt = report.get("local_receipt") if isinstance(report, dict) else {}
    print(json.dumps({
        "valid": not errors,
        "candidate_id": receipt.get("candidate_id") if isinstance(receipt, dict) else None,
        "receipt_sha256": receipt.get("receipt_sha256") if isinstance(receipt, dict) else None,
        "errors": errors,
        "scope": "content-integrity and structure only; not run authenticity, identity, independence, or scientific truth",
    }, ensure_ascii=False, indent=2))
    return 0 if not errors else 1


if __name__ == "__main__":
    raise SystemExit(main())
