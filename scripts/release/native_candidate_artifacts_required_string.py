from __future__ import annotations
from pathlib import Path
import re
from typing import Any, Callable
from native_candidate_artifacts_candidate_metadata import (
    _blob,
    _candidate_binary_names,
    _digest,
    _ensure_commit,
    _platform,
    _read_manifest,
    _sha,
    _tree,
    _version,
    github_request,
)
from native_candidate_artifacts_context import REQUIRED_RUNNERS, WORKFLOW_PATH


def _required_string(manifest: dict[str, object], key: str) -> str:
    value = manifest.get(key)
    if not isinstance(value, str) or not value:
        raise ValueError(f"candidate manifest {key} is missing")
    return value


def _verify_run(run: dict[str, object], repository: str, pr_number: int, manifest: dict[str, object]) -> None:
    head_sha = _required_string(manifest, "pr_head_sha")
    if run.get("event") != "pull_request" or run.get("status") != "completed" or run.get("conclusion") != "success":
        raise ValueError("candidate source run is not a successful pull-request run")
    if run.get("path") != WORKFLOW_PATH or run.get("head_sha") != head_sha:
        raise ValueError("candidate source run workflow path or head SHA does not match")
    if not isinstance(run.get("head_branch"), str) or not run["head_branch"].startswith("release/v"):
        raise ValueError("candidate source run is not from a release branch")
    source_repository = run.get("repository")
    if not isinstance(source_repository, dict) or source_repository.get("full_name") != repository:
        raise ValueError("candidate source run repository does not match")
    pull_requests = run.get("pull_requests")
    # GitHub's Actions REST response currently returns [] for pull_request runs.
    # When it does include associations, reject a contradictory association; the
    # immutable PR API response below is the required binding in either shape.
    if isinstance(pull_requests, list) and pull_requests and not any(isinstance(item, dict) and item.get("number") == pr_number for item in pull_requests):
        raise ValueError("candidate source run does not belong to the pull request")


def _verify_pull_request(payload: dict[str, object], repository: str, pr_number: int, merge_sha: str, manifest: dict[str, object], run_head_branch: str) -> None:
    head = payload.get("head")
    base = payload.get("base")
    head_repository = head.get("repo") if isinstance(head, dict) else None
    if (
        payload.get("number") != pr_number
        or payload.get("merged") is not True
        or payload.get("merge_commit_sha") != merge_sha
        or not isinstance(base, dict)
        or base.get("ref") != "master"
        or not isinstance(head, dict)
        or head.get("sha") != _required_string(manifest, "pr_head_sha")
        or not isinstance(head.get("ref"), str)
        or not head["ref"].startswith("release/v")
        or head["ref"] != run_head_branch
        or not isinstance(head_repository, dict)
        or head_repository.get("full_name") != repository
    ):
        raise ValueError("merged pull request does not bind the candidate run to this publication")


def _verify_jobs(payload: dict[str, object]) -> None:
    jobs = payload.get("jobs")
    if not isinstance(jobs, list):
        raise ValueError("candidate jobs response is malformed")
    successful = {
        item.get("name")
        for item in jobs
        if isinstance(item, dict) and item.get("status") == "completed" and item.get("conclusion") == "success"
    }
    for runner in REQUIRED_RUNNERS:
        name = f"Native tools candidate ({runner})"
        if name not in successful:
            raise ValueError(f"required candidate job is not successfully completed: {name}")


def verify_candidate(
    repo: Path,
    candidate: Path,
    merge_sha: str,
    repository: str,
    pr_number: int,
    *,
    github_request: Callable[[str, Path], dict[str, object]] = github_request,
) -> dict[str, object]:
    """Verify candidate bytes/provenance against the actual merge before release."""
    repo, candidate = repo.resolve(), candidate.resolve()
    merge_sha = _sha(merge_sha, "merge SHA")
    manifest = _read_manifest(candidate)
    if _required_string(manifest, "repository") != repository or manifest.get("pr_number") != pr_number:
        raise ValueError("candidate manifest repository or PR number does not match")
    for key in ("tested_sha", "tested_tree", "image_os", "image_version", "rustc_version", "cargo_version"):
        _required_string(manifest, key)
    _sha(_required_string(manifest, "tested_sha"), "candidate tested SHA")
    run_id = _required_string(manifest, "run_id")
    if not run_id.isdecimal():
        raise ValueError("candidate manifest run ID is malformed")
    run = github_request(f"repos/{repository}/actions/runs/{run_id}", repo)
    if str(run.get("id")) != run_id:
        raise ValueError("candidate source run ID does not match")
    _verify_run(run, repository, pr_number, manifest)
    pull_request = github_request(f"repos/{repository}/pulls/{pr_number}", repo)
    run_head_branch = run.get("head_branch")
    if not isinstance(run_head_branch, str):
        raise ValueError("candidate source run head branch is missing")
    _verify_pull_request(pull_request, repository, pr_number, merge_sha, manifest, run_head_branch)
    tested_sha = _sha(_required_string(manifest, "tested_sha"), "candidate tested SHA")
    _ensure_commit(repo, tested_sha)
    if _tree(repo, tested_sha) != _required_string(manifest, "tested_tree"):
        raise ValueError("candidate tested SHA tree does not match the recorded tested tree")
    _verify_jobs(github_request(f"repos/{repository}/actions/runs/{run_id}/jobs?per_page=100", repo))
    if _tree(repo, merge_sha) != _required_string(manifest, "tested_tree"):
        raise ValueError("actual merge tree does not equal the tested candidate tree")
    cargo_toml, cargo_lock = _blob(repo, merge_sha, "Cargo.toml"), _blob(repo, merge_sha, "Cargo.lock")
    if _version(cargo_toml) != _required_string(manifest, "version"):
        raise ValueError("merge package version does not match candidate")
    if _digest(cargo_toml) != _required_string(manifest, "cargo_toml_sha256") or _digest(cargo_lock) != _required_string(manifest, "cargo_lock_sha256"):
        raise ValueError("merge package metadata does not match candidate")
    target_triple = _required_string(manifest, "target_triple")
    platform, architecture, _ = _platform(target_triple)
    runner = _required_string(manifest, "runner")
    expected_runner_prefix = {"linux": "ubuntu-", "macos": "macos-", "windows": "windows-"}[platform]
    if runner not in REQUIRED_RUNNERS or not runner.startswith(expected_runner_prefix):
        raise ValueError("candidate runner OS does not match the target triple")
    if manifest.get("platform") != platform or manifest.get("architecture") != architecture:
        raise ValueError("candidate platform or architecture does not match target triple")
    hashes = manifest.get("binary_sha256")
    expected_names = set(_candidate_binary_names(target_triple))
    if not isinstance(hashes, dict) or set(hashes) != expected_names:
        raise ValueError("candidate binary hash manifest is malformed")
    for name in expected_names:
        expected = hashes[name]
        if not isinstance(expected, str) or not re.fullmatch(r"[0-9a-f]{64}", expected):
            raise ValueError(f"candidate binary SHA-256 is malformed: {name}")
        try:
            actual = _digest((candidate / name).read_bytes())
        except OSError as error:
            raise ValueError(f"candidate binary is missing: {name}") from error
        if actual != expected:
            raise ValueError(f"candidate binary SHA-256 does not match: {name}")
    return manifest
