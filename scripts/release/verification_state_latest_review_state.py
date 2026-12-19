from __future__ import annotations
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import time
from typing import Any, Iterable
from verification_state_context import CONFIGURATION_PIPELINE, DOCUMENTATION_PIPELINE, TRUSTED_BOT
from verification_state_context_digest import utc_now
from verification_state_review_receipt_state import (
    flatten_pages,
    gh_json,
    pr_head_sha,
    review_receipt_state,
    unresolved_thread_count,
)


def latest_review_state(comments: Iterable[object], head_sha: str) -> dict[str, object] | None:
    matching = [
        comment for comment in comments
        if isinstance(comment, dict)
        and isinstance(comment.get("user"), dict)
        and comment["user"].get("login") == TRUSTED_BOT
        and comment["user"].get("type") == "Bot"
        and isinstance(comment.get("body"), str)
        and (review_receipt_state(comment["body"]) or {}).get("commit_sha") == head_sha
    ]
    latest = max(
        matching,
        key=lambda comment: (str(comment.get("updated_at", "")), str(comment.get("id", ""))),
        default=None,
    )
    if not latest:
        return None
    state = review_receipt_state(latest["body"])
    return state if state and state.get("commit_sha") == head_sha else None


def latest_review_complete(comments: Iterable[object], head_sha: str) -> bool:
    state = latest_review_state(comments, head_sha)
    return bool(state and state.get("status") == "completed")


def live_review_flags(repository: str, pr_number: int, head_sha: str) -> dict[str, object]:
    comments = flatten_pages(gh_json([
        "gh", "api", "--paginate", "--slurp", f"repos/{repository}/issues/{pr_number}/comments?per_page=100",
    ]))
    owner, name = repository.split("/", 1)
    query = (
        "query($owner:String!,$repo:String!,$number:Int!,$endCursor:String){repository(owner:$owner,name:$repo){"
        "pullRequest(number:$number){reviewThreads(first:100,after:$endCursor){nodes{isResolved}pageInfo{hasNextPage,endCursor}}}}}"
    )
    pages = flatten_pages(gh_json([
        "gh", "api", "graphql", "--paginate", "--slurp", "-f", f"query={query}",
        "-F", f"owner={owner}", "-F", f"repo={name}", "-F", f"number={pr_number}", "-F", "endCursor=null",
    ]))
    review_state = latest_review_state(comments, head_sha)
    return {
        "review_complete": bool(review_state and review_state.get("status") == "completed"),
        "review_status": review_state.get("status") if review_state else None,
        "unresolved_threads": unresolved_thread_count(pages),
        "review_head_sha": head_sha,
    }


def wait_for_review(
    repository: str,
    pr_number: int,
    expected_head_sha: str,
    timeout_seconds: float = 1_200,
    poll_seconds: float = 10,
    *,
    monotonic: Any = time.monotonic,
    sleep: Any = time.sleep,
) -> dict[str, object]:
    """同一headの自動レビューだけを待ち、更新・失敗・期限切れは通さない。"""
    deadline = monotonic() + timeout_seconds
    while True:
        if pr_head_sha(repository, pr_number) != expected_head_sha:
            raise ValueError("GitHub PR head changed while waiting for automatic review")
        review = live_review_flags(repository, pr_number, expected_head_sha)
        status = review.get("review_status")
        if status == "completed":
            return review
        if status in {"failed", "error", "cancelled"}:
            raise ValueError("automatic review failed for the expected PR head")
        if status not in {None, "in_progress", "running"}:
            raise ValueError("automatic review returned an unexpected state for the expected PR head")
        remaining = deadline - monotonic()
        if remaining <= 0:
            raise ValueError("timed out waiting for automatic review of the expected PR head")
        sleep(min(poll_seconds, remaining))


def run_pipeline(repo: Path, step: tuple[str, tuple[str, ...]]) -> dict[str, object]:
    name, command = step
    started_at = utc_now()
    result = subprocess.run(command, cwd=repo, check=False)
    return {
        "name": name,
        "command": list(command),
        "exit_code": result.returncode,
        "started_at": started_at,
        "finished_at": utc_now(),
    }


def run_configuration_pipeline(repo: Path) -> list[dict[str, object]]:
    results = []
    for name, arguments in CONFIGURATION_PIPELINE:
        result = run_pipeline(repo, (name, (sys.executable, *arguments)))
        result["command"] = ["python3", *arguments]
        results.append(result)
    return results


def run_documentation_pipeline(repo: Path) -> list[dict[str, object]]:
    results = []
    for name, arguments in DOCUMENTATION_PIPELINE:
        result = run_pipeline(repo, (name, (sys.executable, *arguments)))
        result["command"] = ["python3", *arguments]
        results.append(result)
    return results


def run_scoped_pipeline(repo: Path, targets: tuple[str, ...]) -> list[dict[str, object]]:
    results = []
    for target in targets:
        result = run_pipeline(repo, (f"scoped:{target}", (sys.executable, target)))
        result["command"] = ["python3", target]
        results.append(result)
    return results


def write_receipt(receipt: Path, payload: dict[str, object]) -> None:
    receipt.parent.mkdir(parents=True, exist_ok=True)
    receipt.write_text(json.dumps(payload, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def file_identity(path: Path, label: str) -> dict[str, str]:
    try:
        resolved = path.expanduser().resolve(strict=True)
        return {
            "path": str(resolved),
            "sha256": hashlib.sha256(resolved.read_bytes()).hexdigest(),
        }
    except OSError as error:
        raise ValueError(f"local verification environment cannot identify {label}") from error


def command_identity(command: str) -> dict[str, str]:
    path = shutil.which(command)
    if path is None:
        raise ValueError(f"local verification environment cannot find {command}")
    return file_identity(Path(path), command)
