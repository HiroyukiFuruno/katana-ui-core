#!/usr/bin/env python3
"""release-preflight の最終 scope を source-bound receipt に固定する。"""

from __future__ import annotations

import argparse
import json
from pathlib import Path
import re

SHA = re.compile(r"^[0-9a-f]{40}$")
EVENT_VALUE = re.compile(r"^[A-Za-z0-9_.:-]{1,128}$")


def receipt(repository: str, base_sha: str, head_sha: str, run_id: str, run_attempt: str, event_action: str, event_updated_at: str, scope: str, full_result: str, scoped_result: str, preflight_result: str) -> dict[str, object]:
    if not SHA.fullmatch(base_sha) or not SHA.fullmatch(head_sha) or not run_id.isdecimal() or int(run_id) <= 0 or not run_attempt.isdecimal() or int(run_attempt) <= 0:
        raise ValueError("receipt identity is invalid")
    if not EVENT_VALUE.fullmatch(event_action) or not EVENT_VALUE.fullmatch(event_updated_at):
        raise ValueError("pull request event identity is invalid")
    if scope not in {"full", "automation", "documentation", "release-metadata"}:
        raise ValueError("receipt scope is invalid")
    if preflight_result not in {"success", "pending"}:
        raise ValueError("preflight did not succeed")
    if scope == "full" and (full_result != "success" or scoped_result != "skipped"):
        if not (full_result == "pending" and scoped_result == "skipped" and preflight_result == "pending"):
            raise ValueError("full receipt results are inconsistent")
    if scope != "full" and (scoped_result != "success" or full_result != "skipped"):
        raise ValueError("scoped receipt results are inconsistent")
    return {
        "schema_version": 2,
        "repository": repository,
        "base_sha": base_sha,
        "head_sha": head_sha,
        "run_id": run_id,
        "run_attempt": run_attempt,
        "event_action": event_action,
        "event_updated_at": event_updated_at,
        "scope": scope,
        "full_result": full_result,
        "scoped_result": scoped_result,
        "preflight_result": preflight_result,
    }


def verify(path: Path, repository: str, base_sha: str, head_sha: str, run_id: str, run_attempt: str, event_action: str, event_updated_at: str) -> str:
    value = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(value, dict):
        raise ValueError("receipt root is invalid")
    expected = {"repository": repository, "base_sha": base_sha, "head_sha": head_sha, "run_id": run_id, "run_attempt": run_attempt, "event_action": event_action, "event_updated_at": event_updated_at}
    if any(value.get(key) != item for key, item in expected.items()):
        raise ValueError("receipt identity does not match the candidate")
    checked = receipt(repository, base_sha, head_sha, run_id, run_attempt, event_action, event_updated_at, value.get("scope"), value.get("full_result"), value.get("scoped_result"), value.get("preflight_result"))
    if value != checked:
        raise ValueError("receipt contents are not canonical")
    return str(value["scope"])


def main() -> int:
    parser = argparse.ArgumentParser()
    for name in ("repository", "base-sha", "head-sha", "run-id", "run-attempt", "event-action", "event-updated-at"):
        parser.add_argument("--" + name, required=True)
    for name in ("scope", "full-result", "scoped-result", "preflight-result"):
        parser.add_argument("--" + name)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--verify", type=Path)
    args = parser.parse_args()
    if args.verify is not None:
        print(verify(args.verify, args.repository, args.base_sha, args.head_sha, args.run_id, args.run_attempt, args.event_action, args.event_updated_at))
        return 0
    if args.output is None:
        raise ValueError("--output is required when creating a receipt")
    if any(value is None for value in (args.scope, args.full_result, args.scoped_result, args.preflight_result)):
        raise ValueError("receipt creation arguments are incomplete")
    value = receipt(args.repository, args.base_sha, args.head_sha, args.run_id, args.run_attempt, args.event_action, args.event_updated_at, args.scope, args.full_result, args.scoped_result, args.preflight_result)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(value, sort_keys=True) + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
