#!/usr/bin/env python3
"""Create and fail-closed verify reusable native release-binary candidates.

The candidate is built in required PR CI.  It is not a release asset: after
merge, this module verifies the producing Actions run, the merge tree, source
metadata and byte hashes before creating a release archive with the merge SHA.
"""

from __future__ import annotations

import argparse
from dataclasses import asdict, dataclass
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
from typing import Any, Callable
import zipfile


MANIFEST_NAME = "native-candidate-manifest.json"
BINARY_NAMES = ("katana-ui-core-native-ime-evidence", "kuc-native-ime-verify")
REQUIRED_RUNNERS = ("macos-latest", "ubuntu-24.04", "windows-latest")
WORKFLOW_PATH = ".github/workflows/release-preflight.yml"
SHA_RE = re.compile(r"^[0-9a-f]{40,64}$")


@dataclass(frozen=True)
class CandidateMetadata:
    repository: str
    pr_number: int
    pr_head_sha: str
    tested_sha: str
    run_id: str
    runner: str
    image_os: str
    image_version: str
    target_triple: str
    rustc_version: str
    cargo_version: str


def _command(repo: Path, *args: str) -> str:
    return subprocess.check_output(args, cwd=repo, text=True, encoding="utf-8").strip()


def _sha(value: str, label: str) -> str:
    if not SHA_RE.fullmatch(value):
        raise ValueError(f"{label} is not a commit SHA")
    return value


def _blob(repo: Path, revision: str, relative: str) -> bytes:
    try:
        return subprocess.check_output(("git", "show", f"{revision}:{relative}"), cwd=repo)
    except subprocess.CalledProcessError as error:
        raise ValueError(f"candidate source lacks {relative}") from error


def _tree(repo: Path, revision: str) -> str:
    try:
        return _command(repo, "git", "rev-parse", f"{revision}^{{tree}}")
    except subprocess.CalledProcessError as error:
        raise ValueError(f"cannot resolve tree for {revision}") from error


def _ensure_commit(repo: Path, revision: str) -> None:
    """Make the PR synthetic merge commit available or reject reuse."""
    try:
        _command(repo, "git", "cat-file", "-e", f"{revision}^{{commit}}")
        return
    except subprocess.CalledProcessError:
        pass
    try:
        _command(repo, "git", "fetch", "--no-tags", "origin", revision)
        _command(repo, "git", "cat-file", "-e", f"{revision}^{{commit}}")
    except subprocess.CalledProcessError as error:
        raise ValueError("candidate tested SHA cannot be fetched for tree verification") from error


def _version(cargo_toml: bytes) -> str:
    match = re.search(rb"(?m)^version\s*=\s*\"([^\"]+)\"\s*$", cargo_toml)
    if match is None:
        raise ValueError("Cargo.toml workspace version is missing")
    return match.group(1).decode("utf-8")


def _platform(target_triple: str) -> tuple[str, str, str]:
    parts = target_triple.split("-")
    if len(parts) < 3 or not all(parts):
        raise ValueError("target triple is malformed")
    if "windows" in target_triple:
        platform, suffix = "windows", ".exe"
    elif "apple" in target_triple:
        platform, suffix = "macos", ""
    elif "linux" in target_triple:
        platform, suffix = "linux", ""
    else:
        raise ValueError("target triple has an unsupported OS family")
    return platform, parts[0], suffix


def _candidate_binary_names(target_triple: str) -> tuple[str, ...]:
    _, _, suffix = _platform(target_triple)
    return tuple(name + suffix for name in BINARY_NAMES)


def _digest(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def _write_json(path: Path, value: dict[str, object]) -> None:
    path.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def create_candidate(repo: Path, binary_dir: Path, output: Path, metadata: CandidateMetadata) -> Path:
    """Copy the exact release binaries and bind them to immutable PR CI inputs."""
    repo, binary_dir, output = repo.resolve(), binary_dir.resolve(), output.resolve()
    if metadata.pr_number <= 0 or not metadata.repository or not metadata.run_id:
        raise ValueError("candidate repository, run ID, and positive PR number are required")
    if metadata.runner not in REQUIRED_RUNNERS:
        raise ValueError("candidate runner is not an approved native matrix runner")
    tested_sha = _sha(metadata.tested_sha, "tested SHA")
    pr_head_sha = _sha(metadata.pr_head_sha, "PR head SHA")
    platform, architecture, _ = _platform(metadata.target_triple)
    expected_runner_prefix = {"linux": "ubuntu-", "macos": "macos-", "windows": "windows-"}[platform]
    if not metadata.runner.startswith(expected_runner_prefix):
        raise ValueError("candidate runner OS does not match the target triple")
    if not all((metadata.image_os, metadata.image_version, metadata.rustc_version, metadata.cargo_version)):
        raise ValueError("candidate environment identity is incomplete")
    cargo_toml, cargo_lock = _blob(repo, tested_sha, "Cargo.toml"), _blob(repo, tested_sha, "Cargo.lock")
    output.mkdir(parents=True, exist_ok=False)
    binary_hashes: dict[str, str] = {}
    for name in _candidate_binary_names(metadata.target_triple):
        source = binary_dir / name
        if not source.is_file():
            raise ValueError(f"candidate binary is missing: {name}")
        data = source.read_bytes()
        (output / name).write_bytes(data)
        binary_hashes[name] = _digest(data)
    manifest: dict[str, object] = {
        "schema_version": 1,
        **asdict(metadata),
        "tested_tree": _tree(repo, tested_sha),
        "version": _version(cargo_toml),
        "cargo_toml_sha256": _digest(cargo_toml),
        "cargo_lock_sha256": _digest(cargo_lock),
        "platform": platform,
        "architecture": architecture,
        "binary_sha256": binary_hashes,
    }
    _write_json(output / MANIFEST_NAME, manifest)
    return output


def github_request(endpoint: str, repo: Path) -> dict[str, object]:
    raw = _command(repo, "gh", "api", endpoint)
    value = json.loads(raw)
    if not isinstance(value, dict):
        raise ValueError("GitHub API response is not an object")
    return value


def _read_manifest(candidate: Path) -> dict[str, object]:
    try:
        value = json.loads((candidate / MANIFEST_NAME).read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise ValueError("candidate manifest is unavailable or invalid") from error
    if not isinstance(value, dict) or value.get("schema_version") != 1:
        raise ValueError("candidate manifest schema is unsupported")
    return value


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


def repackage_candidate(repo: Path, candidate: Path, output: Path, merge_sha: str, manifest: dict[str, object]) -> Path:
    """Make the final OS archive without rebuilding, retaining candidate provenance."""
    repo, candidate, output = repo.resolve(), candidate.resolve(), output.resolve()
    merge_sha = _sha(merge_sha, "merge SHA")
    target_triple = _required_string(manifest, "target_triple")
    platform, architecture, _ = _platform(target_triple)
    names = _candidate_binary_names(target_triple)
    binary_hashes = {name: _digest((candidate / name).read_bytes()) for name in names}
    output.mkdir(parents=True, exist_ok=True)
    archive = output / f"kuc-native-ime-tools-v{_required_string(manifest, 'version')}-{platform}-{architecture}.zip"
    final_manifest = {
        "schema_version": 2,
        "version": _required_string(manifest, "version"),
        "revision": merge_sha,
        "platform": platform,
        "architecture": architecture,
        "target_triple": target_triple,
        "native_ime_measured": False,
        "binary_sha256": binary_hashes,
        "build_provenance": {
            key: manifest[key]
            for key in ("repository", "pr_number", "pr_head_sha", "tested_sha", "tested_tree", "run_id", "runner", "image_os", "image_version", "rustc_version", "cargo_version", "cargo_toml_sha256", "cargo_lock_sha256")
        },
    }
    with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as package:
        for name in names:
            if platform == "windows":
                package.write(candidate / name, name)
            else:
                # upload/download-artifact can normalize files to 0644.  Native
                # Unix tools must remain directly executable after extraction.
                entry = zipfile.ZipInfo(name)
                entry.create_system = 3
                entry.compress_type = zipfile.ZIP_DEFLATED
                entry.external_attr = (0o100755 << 16)
                package.writestr(entry, (candidate / name).read_bytes())
        package.writestr("manifest.json", json.dumps(final_manifest, indent=2, sort_keys=True) + "\n")
        package.write(repo / "docs/native-ime-evidence.md", "README.md")
    return archive


def _parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    create = sub.add_parser("create")
    create.add_argument("--repo", type=Path, required=True)
    create.add_argument("--binary-dir", type=Path, required=True)
    create.add_argument("--output", type=Path, required=True)
    for name in ("repository", "pr-head-sha", "tested-sha", "run-id", "runner", "image-os", "image-version", "target-triple", "rustc-version", "cargo-version"):
        create.add_argument(f"--{name}", required=True)
    create.add_argument("--pr-number", type=int, required=True)
    repackage = sub.add_parser("repackage")
    verify = sub.add_parser("verify")
    for action in (verify, repackage):
        action.add_argument("--repo", type=Path, required=True)
        action.add_argument("--candidate", type=Path, required=True)
        action.add_argument("--merge-sha", required=True)
        action.add_argument("--repository", required=True)
        action.add_argument("--pr-number", type=int, required=True)
    repackage.add_argument("--output", type=Path, required=True)
    return parser


def main(argv: list[str] | None = None) -> int:
    args = _parser().parse_args(argv)
    try:
        if args.command == "create":
            metadata = CandidateMetadata(
                repository=args.repository, pr_number=args.pr_number, pr_head_sha=args.pr_head_sha,
                tested_sha=args.tested_sha, run_id=args.run_id, runner=args.runner,
                image_os=args.image_os, image_version=args.image_version, target_triple=args.target_triple,
                rustc_version=args.rustc_version, cargo_version=args.cargo_version,
            )
            print(create_candidate(args.repo, args.binary_dir, args.output, metadata))
            return 0
        manifest = verify_candidate(args.repo, args.candidate, args.merge_sha, args.repository, args.pr_number)
        if args.command == "repackage":
            print(repackage_candidate(args.repo, args.candidate, args.output, args.merge_sha, manifest))
        else:
            print(json.dumps(manifest, sort_keys=True))
        return 0
    except (OSError, ValueError, subprocess.CalledProcessError, json.JSONDecodeError) as error:
        print(f"native candidate artifact verification failed: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
