#!/usr/bin/env python3
"""Draftのレビュー中に全量検査を始めず、未計測の必須チェックを成功にしない。"""

import json
import argparse
import os
from pathlib import Path
import subprocess
import sys


def verification_environment(source_sha: str, checkout_sha: str, environment: dict[str, str]) -> dict[str, str]:
    if checkout_sha == source_sha:
        return {**environment, "GITHUB_SHA": source_sha}
    if checkout_sha == environment.get("GITHUB_SHA"):
        return dict(environment)
    raise ValueError("checkout SHA does not match the PR head or GitHub Actions SHA")


def main(arguments: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--metadata-scope",
        action="store_true",
        help="allow the source-bound metadata-only admission (still requires Ready and review)",
    )
    args = parser.parse_args(arguments)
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
    source_sha = pull_request["head"]["sha"]
    command = [
        sys.executable, str(Path(__file__).with_name("verification_state.py")),
        "verify", "--full-gate", "--repository", event["repository"]["full_name"],
        "--pr-number", str(pull_request["number"]),
        "--expected-pr-head", source_sha,
        "--wait-for-review",
    ]
    if args.metadata_scope:
        command.append("--metadata-scope")
    checkout_sha = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
    # scoped jobだけがPR headをcheckoutする。full CIのsynthetic merge checkoutは保持する。
    environment = verification_environment(source_sha, checkout_sha, dict(os.environ))
    return subprocess.run(command, check=False, env=environment).returncode


if __name__ == "__main__":
    raise SystemExit(main())
