#!/usr/bin/env python3
"""Fail closed before reusing successful full CI for an unchanged product tree."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import subprocess
import sys
from pathlib import Path
from typing import Any


SOURCE_SHA = "9b1dbe07479ceb6fd94bf176d07bf5815345fb30"
READINESS_SCRIPT = "scripts/assert-kuc-release-readiness.py"
REVIEWED_READINESS_SCRIPT_PAIR = (
    "857fb23a4a9ff92c6676cdcf6ad6ddea99708329323d4aedf2b9e437ffe7b0e5",
    "c053692f94166c6346fbcfc33da64e9ef8d729fdf85bcfe6cb9d7e5e00d64dac",
)
ALLOWLIST = frozenset(
    {
        ".github/workflows/test-and-build.yml",
        ".github/workflows/native-ime-contract.yml",
        ".github/workflows/release-preflight.yml",
        ".githooks/pre-commit",
        "Justfile",
        "scripts/hooks/pre_commit_scope.py",
        "scripts/test_hook_policy.py",
        "scripts/test_kuc_guardrails.py",
        "scripts/kuc_guardrails.py",
        "scripts/release/ci_head_reuse.py",
        "scripts/test_ci_head_reuse.py",
        "scripts/test_scoped_ci_contract.py",
        "scripts/release/ci_verification_state.py",
        "scripts/test_ci_verification_state.py",
        "scripts/test_receipt_refresh_subprocess.py",
        "scripts/test_receipt_refresh.py",
        "scripts/test_release_validation_scope.py",
        "scripts/test_review_admission_wait.py",
        READINESS_SCRIPT,
        "scripts/release/verification_state.py",
        "scripts/release/validation_scope.py",
        "scripts/test_release_readiness_routing.py",
        "ci/local-verification.json",
    }
)
WORKFLOWS = {
    ".github/workflows/test-and-build.yml": "Test and Build",
    ".github/workflows/native-ime-contract.yml": "Compile contract",
}
RUNNERS = ("macos-latest", "ubuntu-24.04", "windows-latest")


def command(*args: str, cwd: Path) -> str:
    return subprocess.check_output(args, cwd=cwd, text=True, encoding="utf-8").strip()


def github(*args: str, cwd: Path) -> Any:
    return json.loads(command("gh", "api", *args, cwd=cwd))


def changed_paths(repo: Path, source_sha: str, head_sha: str) -> set[str]:
    raw = subprocess.check_output(("git", "diff", "--no-renames", "--raw", "-z", source_sha, head_sha), cwd=repo)
    paths: set[str] = set()
    records = [record for record in raw.split(b"\0") if record]
    if len(records) % 2:
        raise ValueError("reuse cannot parse raw Git diff")
    for meta, path in zip(records[::2], records[1::2]):
        fields = meta.decode("ascii").split()
        if len(fields) != 5:
            raise ValueError("reuse cannot parse raw Git diff metadata")
        old_mode, new_mode, status = fields[0][1:], fields[1], fields[4]
        valid_mode = (status == "A" and old_mode == "000000" and new_mode in {"100644", "100755"}) or (status == "M" and old_mode == new_mode and new_mode in {"100644", "100755"})
        if not valid_mode:
            raise ValueError("reuse rejects deletions, mode changes, symlinks, and submodules")
        paths.add(path.decode("utf-8"))
    return paths


def reviewed_readiness_script_pair(repo: Path, before_sha: str, after_sha: str) -> bool:
    try:
        before = subprocess.check_output(("git", "show", f"{before_sha}:{READINESS_SCRIPT}"), cwd=repo)
        after = subprocess.check_output(("git", "show", f"{after_sha}:{READINESS_SCRIPT}"), cwd=repo)
    except subprocess.CalledProcessError:
        return False
    return (
        hashlib.sha256(before).hexdigest(),
        hashlib.sha256(after).hexdigest(),
    ) == REVIEWED_READINESS_SCRIPT_PAIR


def successful_jobs(run: dict[str, Any], workflow: str, prefix: str, repo: Path, repository: str, pr_number: int) -> tuple[list[str], list[dict[str, Any]]]:
    if run.get("event") != "pull_request" or run.get("status") != "completed" or run.get("conclusion") != "success":
        return [f"{workflow}: source run is not a completed successful pull-request run"], []
    if run.get("head_sha") != SOURCE_SHA or run.get("repository", {}).get("full_name") != repository:
        return [f"{workflow}: source run repository or head does not match the trusted source"], []
    if not any(pull.get("number") == pr_number for pull in run.get("pull_requests", []) if isinstance(pull, dict)):
        return [f"{workflow}: source run does not belong to the current pull request"], []
    if run.get("path") != workflow:
        return [f"{workflow}: source workflow path does not match"], []
    jobs = github(f"repos/{repository}/actions/runs/{run['id']}/jobs?per_page=100", cwd=repo).get("jobs", [])
    names = {job.get("name") for job in jobs if job.get("status") == "completed" and job.get("conclusion") == "success"}
    missing = [f"{prefix} ({runner})" for runner in RUNNERS if f"{prefix} ({runner})" not in names]
    return [f"{workflow}: successful source run lacks {name}" for name in missing], jobs


def verify(repo: Path, repository: str, head_sha: str, pr_number: int, tested_sha: str | None = None) -> tuple[list[str], dict[str, tuple[dict[str, Any], list[dict[str, Any]]]]]:
    failures: list[str] = []
    evidence: dict[str, tuple[dict[str, Any], list[dict[str, Any]]]] = {}
    if not tested_sha:
        return ["synthetic merge SHA is required to bind the tested base"], {}
    if head_sha == SOURCE_SHA:
        return ["current head is the source head; reuse is reserved for a later non-product head"], {}
    try:
        try:
            command("git", "cat-file", "-e", f"{SOURCE_SHA}^{{commit}}", cwd=repo)
        except subprocess.CalledProcessError:
            command("git", "fetch", "--no-tags", "origin", SOURCE_SHA, cwd=repo)
            command("git", "cat-file", "-e", f"{SOURCE_SHA}^{{commit}}", cwd=repo)
        command("git", "diff", "--check", SOURCE_SHA, head_sha, cwd=repo)
        source_parent = command("git", "show", "-s", "--format=%P", SOURCE_SHA, cwd=repo).split()
        merge_parents = command("git", "show", "-s", "--format=%P", tested_sha, cwd=repo).split()
        if len(source_parent) != 1 or len(merge_parents) != 2 or merge_parents[0] != source_parent[0] or merge_parents[1] != head_sha:
            return ["synthetic merge parents do not bind the current PR head to the trusted source base"], {}
    except subprocess.CalledProcessError as error:
        return [f"Git source verification failed: {error}"], {}
    changed = changed_paths(repo, SOURCE_SHA, head_sha)
    if "Justfile" in changed:
        from validation_scope import REVIEWED_JUSTFILE_PAIR
        try:
            before = subprocess.check_output(("git", "show", f"{SOURCE_SHA}:Justfile"), cwd=repo)
            after = subprocess.check_output(("git", "show", f"{head_sha}:Justfile"), cwd=repo)
            if (hashlib.sha256(before).hexdigest(), hashlib.sha256(after).hexdigest()) != REVIEWED_JUSTFILE_PAIR:
                failures.append("Justfile delta is not the reviewed guardrail dispatcher")
        except subprocess.CalledProcessError:
            failures.append("Justfile delta could not be verified")
    if READINESS_SCRIPT in changed and not reviewed_readiness_script_pair(repo, SOURCE_SHA, head_sha):
        failures.append("release readiness delta is not the reviewed source pair")
    unexpected = sorted(changed - ALLOWLIST)
    if unexpected:
        failures.append("current head changes product or unapproved files: " + ", ".join(unexpected))
    if not changed:
        failures.append("current head has no source delta")
    for workflow, display_name in WORKFLOWS.items():
        try:
            runs = github(f"repos/{repository}/actions/runs?event=pull_request&head_sha={SOURCE_SHA}&per_page=100", cwd=repo).get("workflow_runs", [])
        except (subprocess.CalledProcessError, json.JSONDecodeError) as error:
            failures.append(f"{workflow}: GitHub run evidence is unavailable: {error}")
            continue
        candidates = [run for run in runs if run.get("path") == workflow]
        if not candidates:
            failures.append(f"{workflow}: no GitHub Actions source run exists for the trusted source head")
            continue
        matching = []
        for run in candidates:
            job_failures, jobs = successful_jobs(run, workflow, display_name, repo, repository, pr_number)
            if not job_failures:
                matching.append((run, jobs))
        if not matching:
            failures.append(f"{workflow}: no source run proves all three required runner jobs succeeded")
        else:
            evidence[workflow] = matching[0]
    return failures, evidence


def environment_from_log(run_id: object, job: dict[str, Any], repo: Path) -> tuple[str, str]:
    log = command("gh", "run", "view", str(run_id), "--job", str(job["id"]), "--log", cwd=repo)
    image = re.search(r"Runner Image\s*\r?\n.*?Version:\s*([^\r\n]+)", log, re.DOTALL)
    rustc = re.search(r"(rustc\s+[0-9]+\.[0-9]+\.[0-9]+(?:-[^\s]+)?\s+\([^)]*\))", log)
    if image is None or rustc is None:
        raise ValueError("source job log lacks Image Version or rustc version")
    return image.group(1).strip(), rustc.group(1).strip()


def environment_matches(evidence: dict[str, tuple[dict[str, Any], list[dict[str, Any]]]], workflow: str, runner: str, repo: Path) -> list[str]:
    if workflow not in evidence:
        return ["requested workflow has no verified source evidence"]
    run, jobs = evidence[workflow]
    expected_name = f"{WORKFLOWS[workflow]} ({runner})"
    job = next((item for item in jobs if item.get("name") == expected_name and item.get("conclusion") == "success"), None)
    if job is None:
        return [f"source evidence has no successful {expected_name}"]
    old_image, old_rustc = environment_from_log(run["id"], job, repo)
    current_image = os.environ.get("ImageVersion", "").strip()
    current_rustc = command("rustc", "--version", cwd=repo)
    if not current_image:
        return ["current runner ImageVersion is unavailable"]
    failures = []
    if old_image != current_image:
        failures.append("runner ImageVersion differs")
    if old_rustc != current_rustc:
        failures.append("rustc version differs")
    return failures


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", type=Path, default=Path.cwd())
    parser.add_argument("--repository", required=True)
    parser.add_argument("--head-sha", required=True)
    parser.add_argument("--pr-number", type=int, required=True)
    parser.add_argument("--tested-sha", required=True)
    parser.add_argument("--workflow", choices=tuple(WORKFLOWS))
    parser.add_argument("--runner", choices=RUNNERS)
    parser.add_argument("--github-output", type=Path)
    args = parser.parse_args()
    try:
        failures, evidence = verify(args.repo.resolve(), args.repository, args.head_sha, args.pr_number, args.tested_sha)
        if args.workflow or args.runner:
            if not args.workflow or not args.runner:
                raise ValueError("--workflow and --runner must be used together")
            if not failures:
                failures.extend(environment_matches(evidence, args.workflow, args.runner, args.repo.resolve()))
    except (OSError, ValueError, KeyError, TypeError) as error:
        failures = [f"reuse verification failed closed: {error}"]
    if args.github_output:
        args.github_output.open("a", encoding="utf-8").write(f"reuse={'false' if failures else 'true'}\n")
    if failures:
        print("CI head reuse rejected; execute the full product matrix: " + "; ".join(failures), file=sys.stderr)
        return 1
    print(f"CI head reuse verified: source={SOURCE_SHA} current={args.head_sha}; old source success is evidence only, not current execution")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
