#!/usr/bin/env python3
"""Draftのレビュー中に全量検査を始めず、未計測の必須チェックを成功にしない。"""

import json
import os
from pathlib import Path
import subprocess
import sys


def main() -> int:
    event_name = os.environ["GITHUB_EVENT_NAME"]
    if event_name == "workflow_dispatch":
        return 0
    if event_name != "pull_request":
        raise ValueError(f"unsupported full-gate event: {event_name}")
    pull_request = json.loads(Path(os.environ["GITHUB_EVENT_PATH"]).read_text(encoding="utf-8"))["pull_request"]
    if not pull_request["head"]["ref"].startswith("release/v"):
        return 0
    draft = pull_request["draft"]
    if not isinstance(draft, bool):
        raise ValueError("pull_request.draft must be boolean")
    if draft:
        print("::error::Full release verification awaits Ready for review; Draft is not a passing gate.")
        return 1
    event = json.loads(Path(os.environ["GITHUB_EVENT_PATH"]).read_text(encoding="utf-8"))
    command = [
        sys.executable, str(Path(__file__).with_name("verification_state.py")),
        "verify", "--full-gate", "--repository", event["repository"]["full_name"],
        "--pr-number", str(pull_request["number"]),
        "--expected-pr-head", pull_request["head"]["sha"],
        "--wait-for-review",
    ]
    return subprocess.run(command, check=False).returncode


if __name__ == "__main__":
    raise SystemExit(main())
