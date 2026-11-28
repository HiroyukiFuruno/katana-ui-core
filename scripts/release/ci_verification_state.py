#!/usr/bin/env python3
"""別head・別workflowの成功を誤採用しないよう、GitHubの実行結果を照合する。"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
from typing import Any
from urllib.parse import urlparse


REQUIRED_CHECKS = (
    ("test-and-build.yml", "Test and Build (macos-latest)"),
    ("test-and-build.yml", "Test and Build (ubuntu-24.04)"),
    ("test-and-build.yml", "Test and Build (windows-latest)"),
    ("native-ime-contract.yml", "Compile contract (macos-latest)"),
    ("native-ime-contract.yml", "Compile contract (ubuntu-24.04)"),
    ("native-ime-contract.yml", "Compile contract (windows-latest)"),
    ("release-preflight.yml", "preflight"),
)
RUN_ID_RE = re.compile(r"/actions/runs/(\d+)(?:/|$)")
JOB_ID_RE = re.compile(r"/job/(\d+)(?:/|$)")


def _run_id(url: object, repository: str) -> str | None:
    if not isinstance(url, str):
        return None
    parsed = urlparse(url)
    prefix = f"/{repository}/actions/runs/"
    if parsed.scheme != "https" or parsed.netloc != "github.com" or not parsed.path.startswith(prefix):
        return None
    match = RUN_ID_RE.search(parsed.path)
    return match.group(1) if match else None


def _latest(entries: list[dict[str, Any]], repository: str, run_metadata: dict[str, dict[str, Any]]) -> dict[str, Any] | None:
    if not entries:
        return None

    def sort_key(item: dict[str, Any]) -> tuple[str, int, int, int, int, str, str]:
        url = item.get("detailsUrl")
        run_id = _run_id(url, repository)
        metadata = run_metadata.get(run_id or "", {})
        job_match = JOB_ID_RE.search(url) if isinstance(url, str) else None
        return (
            str(metadata.get("created_at") or ""),
            int(metadata.get("run_attempt") or 0),
            int(run_id or 0),
            int(item.get("conclusion") != "SKIPPED"),
            int(job_match.group(1)) if job_match else 0,
            str(item.get("startedAt") or ""),
            str(item.get("completedAt") or ""),
        )

    return max(entries, key=sort_key)


def parse_ci_state(
    repository: str,
    expected_head: str,
    pull_request: dict[str, Any],
    run_metadata: dict[str, dict[str, Any]],
) -> dict[str, Any]:
    """必須7件の欠落や不一致を検証済みと取り違えないよう、実行元も照合する。"""
    actual_head = pull_request.get("headRefOid")
    result: dict[str, Any] = {
        "full_ci_passed": None,
        "expected_head": expected_head,
        "actual_head": actual_head,
        "head_matches": actual_head == expected_head,
        "checks": {},
        "reasons": [],
        "evidence": [],
    }
    if actual_head != expected_head:
        result["full_ci_passed"] = False
        result["reasons"].append("pull request head does not match expected head")

    rollup = pull_request.get("statusCheckRollup")
    if not isinstance(rollup, list):
        result["reasons"].append("statusCheckRollup is missing or malformed")
        result["full_ci_passed"] = False
        return result

    all_passed = result["head_matches"]
    for workflow, check_name in REQUIRED_CHECKS:
        entry = _latest([item for item in rollup if isinstance(item, dict) and item.get("name") == check_name], repository, run_metadata)
        key = f"{workflow}:{check_name}"
        check: dict[str, Any] = {"workflow": workflow, "name": check_name, "passed": False}
        result["checks"][key] = check
        if entry is None:
            result["reasons"].append(f"missing required check: {check_name}")
            all_passed = False
            continue
        url = entry.get("detailsUrl")
        run_id = _run_id(url, repository)
        check.update({"run_url": url, "run_id": run_id, "status": entry.get("status"), "conclusion": entry.get("conclusion")})
        metadata = run_metadata.get(run_id or "")
        if metadata is None:
            result["reasons"].append(f"missing run metadata: {check_name}")
            all_passed = False
            continue
        expected_path = f".github/workflows/{workflow}"
        metadata_repository = metadata.get("repository")
        repository_name = metadata_repository.get("full_name") if isinstance(metadata_repository, dict) else None
        consistent = (
            metadata.get("head_sha") == expected_head
            and metadata.get("event") == "pull_request"
            and metadata.get("path") == expected_path
            and repository_name == repository
            and metadata.get("status") == "completed"
            and metadata.get("conclusion") == "success"
        )
        check["metadata"] = {"head_sha": metadata.get("head_sha"), "event": metadata.get("event"), "path": metadata.get("path"), "repository": repository_name, "status": metadata.get("status"), "conclusion": metadata.get("conclusion")}
        if not consistent:
            result["reasons"].append(f"stale or inconsistent run metadata: {check_name}")
            all_passed = False
            continue
        if entry.get("status") != "COMPLETED" or entry.get("conclusion") != "SUCCESS":
            result["reasons"].append(f"required check is not completed successfully: {check_name}")
            all_passed = False
            continue
        check["passed"] = True
        result["evidence"].append({"name": check_name, "workflow": workflow, "run_id": run_id, "run_url": url, "head_sha": expected_head})

    result["full_ci_passed"] = bool(all_passed)
    return result


def _gh_json(arguments: list[str]) -> dict[str, Any]:
    completed = subprocess.run(["gh", *arguments], check=True, capture_output=True, text=True, encoding="utf-8")
    payload = json.loads(completed.stdout)
    if not isinstance(payload, dict):
        raise ValueError("GitHub response must be an object")
    return payload


def inspect_ci(repository: str, pr_number: int, expected_head: str) -> dict[str, Any]:
    """実行元と対象headを読み直し、古い検査結果の流用を防ぐ。"""
    try:
        pull_request = _gh_json(["pr", "view", str(pr_number), "--repo", repository, "--json", "headRefOid,statusCheckRollup"])
        metadata: dict[str, dict[str, Any]] = {}
        for item in pull_request.get("statusCheckRollup", []):
            run_id = _run_id(item.get("detailsUrl"), repository) if isinstance(item, dict) else None
            if run_id and run_id not in metadata:
                metadata[run_id] = _gh_json(["api", f"repos/{repository}/actions/runs/{run_id}"])
        return parse_ci_state(repository, expected_head, pull_request, metadata)
    except (OSError, subprocess.CalledProcessError, ValueError, json.JSONDecodeError) as error:
        return {"full_ci_passed": None, "expected_head": expected_head, "actual_head": None, "head_matches": False, "checks": {}, "reasons": [f"GitHub inspection unavailable: {error}"], "evidence": []}


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("repository")
    parser.add_argument("pr_number", type=int)
    parser.add_argument("expected_head")
    args = parser.parse_args()
    result = inspect_ci(args.repository, args.pr_number, args.expected_head)
    print(json.dumps(result, indent=2, sort_keys=True))
    return 0 if result["full_ci_passed"] is True else 1


if __name__ == "__main__":
    raise SystemExit(main())
