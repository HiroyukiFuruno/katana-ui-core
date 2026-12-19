from __future__ import annotations
import json
from pathlib import Path
import subprocess
import sys
import tempfile
from typing import Any, Iterable
from verification_state_context import METADATA_ONLY_PATHS


def review_receipt_state(body: str) -> dict[str, object] | None:
    marker = "<!-- codex-review-state:v1 "
    start = body.find(marker)
    end = body.find(" -->", start)
    if start < 0 or end < 0:
        return None
    try:
        state = json.loads(body[start + len(marker):end]).get("code_review")
    except (AttributeError, json.JSONDecodeError):
        return None
    return state if isinstance(state, dict) else None


def review_receipt_matches(body: str, head_sha: str) -> bool:
    state = review_receipt_state(body)
    return bool(state and state.get("commit_sha") == head_sha and state.get("status") == "completed")


def unresolved_thread_count(pages: Iterable[object]) -> int:
    unresolved = 0
    for page in pages:
        try:
            nodes = page["data"]["repository"]["pullRequest"]["reviewThreads"]["nodes"]
        except (KeyError, TypeError):
            raise ValueError("review-thread GraphQL response is incomplete") from None
        if not isinstance(nodes, list):
            raise ValueError("review-thread GraphQL nodes must be a list")
        for node in nodes:
            if not isinstance(node, dict) or type(node.get("isResolved")) is not bool:
                raise ValueError("review-thread resolution state is invalid")
            unresolved += not node["isResolved"]
    return unresolved


def flatten_pages(payload: object) -> list[object]:
    if not isinstance(payload, list):
        raise ValueError("paginated GitHub response must be a JSON list")
    return [item for page in payload for item in (page if isinstance(page, list) else [page])]


def gh_json(command: list[str]) -> object:
    completed = subprocess.run(command, check=True, capture_output=True, text=True, encoding="utf-8")
    return json.loads(completed.stdout)


def pr_head_sha(repository: str, pr_number: int) -> str:
    payload = gh_json(["gh", "api", f"repos/{repository}/pulls/{pr_number}"])
    try:
        head_sha = payload["head"]["sha"]
    except (KeyError, TypeError):
        raise ValueError("pull request head SHA is missing") from None
    if not isinstance(head_sha, str) or not head_sha:
        raise ValueError("pull request head SHA is invalid")
    return head_sha


def verify_metadata_attestation(
    repo: Path, repository: str, pr_number: int, base_sha: str, head_sha: str,
    head_ref: str, run_id: int, attestation: Path,
) -> bool:
    result = subprocess.run(
        (
            sys.executable, str(Path(__file__).with_name("trusted_metadata_admission.py")),
            "verify-admission", "--repo", str(repo), "--repository", repository,
            "--pr-number", str(pr_number), "--base-sha", base_sha,
            "--head-sha", head_sha, "--head-ref", head_ref, "--run-id", str(run_id),
            "--attestation", str(attestation),
        ),
        check=False, capture_output=True, text=True,
    )
    return result.returncode == 0


def metadata_only_trusted_admission(repo: Path, repository: str, pr_number: int, expected_head: str) -> bool:
    """検証済みartifactを現行PR/base/headへ再結合できた場合だけ受け入れる。"""
    pull_request = gh_json(["gh", "api", f"repos/{repository}/pulls/{pr_number}"])
    if not isinstance(pull_request, dict):
        return False
    head = pull_request.get("head")
    base = pull_request.get("base")
    base_sha = base.get("sha") if isinstance(base, dict) else None
    head_sha = head.get("sha") if isinstance(head, dict) else None
    head_ref = head.get("ref") if isinstance(head, dict) else None
    if (
        not isinstance(base_sha, str) or not isinstance(head_sha, str)
        or not isinstance(head_ref, str) or head_sha != expected_head
    ):
        return False
    try:
        changed = subprocess.run(
            ("git", "--no-replace-objects", "-C", str(repo), "diff", "--name-only", f"{base_sha}..{head_sha}"),
            check=True,
            capture_output=True,
            text=True,
            encoding="utf-8",
        ).stdout.splitlines()
    except (OSError, subprocess.CalledProcessError):
        return False
    if set(changed) != METADATA_ONLY_PATHS:
        return False
    runs = gh_json([
        "gh", "api",
        f"repos/{repository}/actions/workflows/metadata-attestation-admission.yml/runs?event=pull_request_target&status=success&head_sha={head_sha}&per_page=100",
    ])
    workflow_runs = runs.get("workflow_runs") if isinstance(runs, dict) else None
    if not isinstance(workflow_runs, list):
        return False
    with tempfile.TemporaryDirectory(prefix="kuc-trusted-metadata-") as directory:
        for run in workflow_runs:
            if not isinstance(run, dict):
                continue
            run_id = run.get("id")
            if (
                not isinstance(run_id, int) or run_id <= 0
                or run.get("head_sha") != head_sha
                or run.get("event") != "pull_request_target"
                or run.get("path") != ".github/workflows/metadata-attestation-admission.yml"
                or run.get("status") != "completed" or run.get("conclusion") != "success"
                or not isinstance(run.get("repository"), dict)
                or run["repository"].get("full_name") != repository
            ):
                continue
            candidate = Path(directory) / str(run_id)
            candidate.mkdir()
            downloaded = subprocess.run(
                ("gh", "run", "download", str(run_id), "--repo", repository,
                 "--name", "kuc-trusted-metadata-attestation", "--dir", str(candidate)),
                check=False, capture_output=True, text=True,
            )
            if downloaded.returncode != 0:
                continue
            attestations = list(candidate.rglob("metadata-attestation.json"))
            if len(attestations) != 1:
                continue
            if verify_metadata_attestation(
                repo, repository, pr_number, base_sha, head_sha, head_ref, run_id, attestations[0],
            ):
                return True
    return False
