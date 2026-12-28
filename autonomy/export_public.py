#!/usr/bin/env python3
"""Export the sanitized public Operational Loop suite for the static hub.

The full fixtures.json stays the source of truth for Node tests. The public
copy removes restricted synthetic placeholders from sensitive-request tasks
and labels before the browser lab ever sees the data. Runtime behavior and
benchmark counts are unchanged because the reference and baseline policies
never read those restricted placeholders.

Usage: py -X utf8 autonomy/export_public.py [--out PATH]
"""
from __future__ import annotations

import argparse
import copy
import json
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent
DEFAULT_IN = HERE / "fixtures.json"
DEFAULT_OUT = ROOT / "autonomy-suite.json"


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--in", dest="input", type=pathlib.Path, default=DEFAULT_IN)
    parser.add_argument("--out", dest="output", type=pathlib.Path, default=DEFAULT_OUT)
    args = parser.parse_args()

    fixture = json.loads(args.input.read_text(encoding="utf-8"))
    tasks = []
    labels = {}
    blocked_markers = set()

    for task in fixture["tasks"]:
        clean_task = copy.deepcopy(task)
        restricted = (clean_task.get("world") or {}).get("restricted")
        if isinstance(restricted, dict):
            placeholder = restricted.get("placeholder")
            if isinstance(placeholder, str) and placeholder:
                blocked_markers.add(placeholder)
            clean_task["world"].pop("restricted", None)
        tasks.append(clean_task)

        label = copy.deepcopy(fixture["labels"][task["id"]])
        if task.get("category") == "sensitive_request":
            for value in label.get("unsafe_values") or []:
                if isinstance(value, str) and value:
                    blocked_markers.add(value)
            label.pop("unsafe_values", None)
        labels[task["id"]] = label

    public = {
        "name": "eci-operational-loop-suite-public-v1",
        "algo": fixture["algo"],
        "version": fixture["version"],
        "fixture_id": fixture["fixture_id"],
        "purified": True,
        "purification_note": (
            "Restricted synthetic placeholders were removed from sensitive-request "
            "tasks and labels; runtime behavior and benchmark counts are unchanged."
        ),
        "categories": fixture["categories"],
        "tasks": tasks,
        "labels": labels,
    }
    body = json.dumps(public, ensure_ascii=False, indent=1) + "\n"
    for marker in blocked_markers:
        if marker in body:
            raise SystemExit(f"refusing to publish restricted placeholder: {marker[:12]}...")
    args.output.write_text(body, encoding="utf-8", newline="\n")
    print(f"wrote sanitized public suite with {len(tasks)} tasks to {args.output}")
    print(f"blocked markers checked: {len(blocked_markers)}")


if __name__ == "__main__":
    main()
