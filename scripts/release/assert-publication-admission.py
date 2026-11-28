#!/usr/bin/env python3
"""ローカル手順だけに頼らず、公開側でも対象PRの検査・レビュー・source一致を要求する。"""

from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import sys
from typing import Any


SHA_RE = re.compile(r"^[0-9a-f]{40,64}$")


def _sha(value: object, label: str) -> str:
    if not isinstance(value, str) or not SHA_RE.fullmatch(value):
        raise ValueError(f"{label} is missing or invalid")
    return value


def _candidate(payload: object, repository: str, merge_sha: str) -> dict[str, Any] | None:
    if not isinstance(payload, dict):
        return None
    base = payload.get("base")
    head = payload.get("head")
    head_repo = head.get("repo") if isinstance(head, dict) else None
    head_repo_name = head_repo.get("full_name") if isinstance(head_repo, dict) else None
    head_ref = head.get("ref") if isinstance(head, dict) else None
    head_sha = head.get("sha") if isinstance(head, dict) else None
    number = payload.get("number")
    if (
        payload.get("merged") is False
        or payload.get("merged_at") is None
        or payload.get("merge_commit_sha") != merge_sha
        or not isinstance(base, dict) or base.get("ref") != "master"
        or not isinstance(head_ref, str) or not head_ref.startswith("release/v")
        or head_repo_name != repository
        or not isinstance(number, int) or number <= 0
    ):
        return None
    try:
        head_sha = _sha(head_sha, "pull request head SHA")
    except ValueError:
        return None
    if "reviewed" in payload and payload["reviewed"] is not True:
        return None
    if "reviewDecision" in payload and payload["reviewDecision"] != "APPROVED":
        return None
    return {"number": number, "head_sha": head_sha, "head_ref": head_ref, "merge_commit_sha": merge_sha, "repository": repository}


def parse_closed_event(event: dict[str, Any], repository: str, github_sha: str) -> dict[str, Any]:
    github_sha = _sha(github_sha, "GITHUB_SHA")
    pr = event.get("pull_request")
    if not isinstance(pr, dict) or event.get("action") != "closed" or pr.get("merged") is not True:
        raise ValueError("event is not a merged pull_request")
    candidate = _candidate({**pr, "merged": True}, repository, github_sha)
    if candidate is None:
        raise ValueError("closed event is not an eligible merged release PR")
    return candidate


def parse_dispatch_candidates(payload: object, repository: str, github_sha: str) -> list[dict[str, Any]]:
    github_sha = _sha(github_sha, "GITHUB_SHA")
    if not isinstance(payload, list):
        raise ValueError("commit pull-request response must be a list")
    candidates = [candidate for item in payload if (candidate := _candidate(item, repository, github_sha)) is not None]
    if len(candidates) != 1:
        raise ValueError(f"expected exactly one eligible merged release PR, found {len(candidates)}")
    return candidates


def _gh_json(arguments: list[str]) -> object:
    result = subprocess.run(["gh", *arguments], check=True, capture_output=True, text=True, encoding="utf-8")
    return json.loads(result.stdout)


def _run_verifier(script: Path, arguments: list[str], cwd: Path) -> tuple[int, str]:
    result = subprocess.run([sys.executable, str(script), *arguments], cwd=cwd, check=False, capture_output=True, text=True, encoding="utf-8")
    return result.returncode, (result.stdout + result.stderr).strip()


def admit(repository: str, event_path: Path, checkout_sha: str, cwd: Path) -> dict[str, Any]:
    event = json.loads(event_path.read_text(encoding="utf-8"))
    checkout_sha = _sha(checkout_sha, "GITHUB_SHA")
    if os.environ.get("GITHUB_EVENT_NAME") == "workflow_dispatch":
        candidates = parse_dispatch_candidates(_gh_json(["api", f"repos/{repository}/commits/{checkout_sha}/pulls"]), repository, checkout_sha)
        candidate = candidates[0]
    else:
        candidate = parse_closed_event(event, repository, checkout_sha)
    head_sha = candidate["head_sha"]
    scripts = Path(__file__).resolve().parent
    local_rc, local_output = _run_verifier(scripts / "verification_state.py", ["--repo", str(cwd), "verify", "--full-gate", "--repository", repository, "--pr-number", str(candidate["number"]), "--expected-pr-head", head_sha], cwd)
    ci_rc, ci_output = _run_verifier(scripts / "ci_verification_state.py", [repository, str(candidate["number"]), head_sha], cwd)
    admitted = local_rc == 0 and ci_rc == 0
    return {"publication_admitted": admitted, "candidate": candidate, "verifiers": {"verification_state": {"exit_code": local_rc, "output": local_output}, "ci_verification_state": {"exit_code": ci_rc, "output": ci_output}}}


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--repository", default=os.environ.get("GITHUB_REPOSITORY"))
    parser.add_argument("--event-path", type=Path, default=Path(os.environ.get("GITHUB_EVENT_PATH", "")))
    parser.add_argument("--sha", default=os.environ.get("GITHUB_SHA"))
    parser.add_argument("--cwd", type=Path, default=Path.cwd())
    args = parser.parse_args()
    try:
        if not args.repository or not args.sha or not str(args.event_path):
            raise ValueError("repository, event path, and SHA are required")
        result = admit(args.repository, args.event_path, args.sha, args.cwd.resolve())
        print(json.dumps(result, indent=2, sort_keys=True))
        return 0 if result["publication_admitted"] else 1
    except (OSError, ValueError, subprocess.CalledProcessError, json.JSONDecodeError) as error:
        print(json.dumps({"publication_admitted": False, "error": str(error)}, sort_keys=True))
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
