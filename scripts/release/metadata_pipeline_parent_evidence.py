from __future__ import annotations
from datetime import datetime, timezone
from pathlib import Path
import subprocess
import sys
from metadata_pipeline_context import METADATA_ONLY_PATHS, SHA
from metadata_pipeline_load_module import (
    api_run,
    commit,
    download_parent_evidence,
    ensure_commit_available,
    git,
    load_module,
    parent_run_ids,
    trusted_run,
)
from metadata_pipeline_replace_once import (
    checkout_version,
    parent_source_matches_base,
    select_unique_parent_proof,
)


def parent_evidence(repo: Path, repository: str, base_sha: str, run_id: str | None = None) -> tuple[dict[str, object], dict[str, object]]:
    verifier = load_module("verify-reusable-release-evidence.py", "kuc_reusable_evidence")
    candidate_ids = ((run_id, None),) if run_id is not None else parent_run_ids(repository)
    proofs: list[tuple[dict[str, object], dict[str, object]]] = []
    evidence = load_module("metadata_evidence.py", "kuc_metadata_evidence_parent_scope")
    base_blobs = evidence.tree_blobs(repo, base_sha) if run_id is None else None
    for candidate_id, listed_source_sha in candidate_ids:
        run: dict[str, object] | None = None
        source_sha = listed_source_sha
        if run_id is not None:
            run = api_run(repository, candidate_id)
            source_sha = run.get("head_sha")
        if not isinstance(source_sha, str) or SHA.fullmatch(source_sha) is None:
            if run_id is not None:
                raise ValueError("parent preflight has an invalid source SHA")
            continue
        if not ensure_commit_available(repo, source_sha):
            if run_id is not None:
                raise ValueError("selected parent preflight source commit is unavailable")
            continue
        if run_id is None:
            try:
                source_blobs = evidence.tree_blobs(repo, source_sha)
                assert base_blobs is not None
                changed = {
                    path for path in set(base_blobs) | set(source_blobs)
                    if base_blobs.get(path) != source_blobs.get(path)
                }
            except (OSError, ValueError, subprocess.CalledProcessError):
                continue
            if changed - METADATA_ONLY_PATHS:
                continue
            run = api_run(repository, candidate_id)
            if run.get("head_sha") != source_sha:
                continue
        if run is None:
            raise ValueError("parent preflight run is missing")
        try:
            source_sha = commit(repo, source_sha, "parent preflight source SHA")
            trusted_run(run, repository, source_sha, f"release/v{checkout_version(repo, source_sha)}", successful=True)
        except ValueError:
            if run_id is not None:
                raise
            continue
        try:
            source_matches = parent_source_matches_base(repo, source_sha, base_sha)
        except (OSError, ValueError, subprocess.CalledProcessError):
            if run_id is not None:
                raise
            continue
        if not source_matches:
            if run_id is not None:
                raise ValueError("selected parent preflight source tree does not match --base-sha")
            continue
        artifact = download_parent_evidence(repository, candidate_id)
        failures = verifier.reuse_failures(
            artifact, run, verifier.content_digest_at_revision(repo, source_sha), repository, source_sha, datetime.now(timezone.utc),
        )
        if failures:
            raise ValueError("parent full-gate evidence is rejected: " + "; ".join(failures))
        proofs.append((artifact, run))
    return select_unique_parent_proof(tuple(proofs))


def run_checks(repo: Path, base_sha: str, head_sha: str, head_ref: str) -> list[dict[str, object]]:
    evidence = load_module("metadata_evidence.py", "kuc_metadata_evidence_checks")
    failures = evidence.metadata_only_failures(repo, base_sha, head_sha)
    if failures:
        raise ValueError("metadata-only delta is rejected: " + "; ".join(failures))
    scope = load_module("validation_scope.py", "kuc_validation_scope")
    if scope.scope(repo, base_sha, head_sha) != "release-metadata":
        raise ValueError("metadata-scoped-validation did not classify the candidate as release-metadata")
    version = checkout_version(repo, head_sha)
    commands = (
        ("resolve-release-version", ("bash", "scripts/release/resolve-release-version.sh", "pull_request", "", head_ref)),
        ("release-target-check", (sys.executable, str(Path(evidence.__file__)), "--repo", str(repo), "--base", base_sha, "--candidate", head_sha)),
        ("cargo-metadata-locked", ("cargo", "metadata", "--locked", "--format-version", "1", "--no-deps")),
        ("cargo-package", ("cargo", "package", "--workspace", "--locked", "--allow-dirty")),
        ("cargo-publish-dry-run", ("cargo", "publish", "--dry-run", "-p", "katana-ui-core", "--locked", "--allow-dirty")),
    )
    checks: list[dict[str, object]] = []
    for name, command in commands:
        result = subprocess.run(command, cwd=repo, check=False, capture_output=True, text=True)
        if result.returncode != 0:
            raise ValueError(f"required scoped check failed: {name}: {(result.stdout + result.stderr).strip()}")
        checks.append({"name": name, "exit_code": 0})
    checks.insert(3, {"name": "metadata-scoped-validation", "exit_code": 0})
    if head_ref != f"release/v{version}":
        raise ValueError("candidate branch does not match checked-out Cargo version")
    return checks


def require_publication_tree(repo: Path, head_sha: str, merge_sha: str) -> None:
    head_tree = git(repo, "rev-parse", "--verify", f"{head_sha}^{{tree}}", text=True).strip()
    merge_tree = git(repo, "rev-parse", "--verify", f"{merge_sha}^{{tree}}", text=True).strip()
    if head_tree != merge_tree:
        raise ValueError("publication merge tree does not match the attested PR head")


def require_ancestor(repo: Path, base_sha: str, head_sha: str) -> None:
    result = subprocess.run(
        ("git", "--no-replace-objects", "-C", str(repo), "merge-base", "--is-ancestor", base_sha, head_sha),
        check=False,
        capture_output=True,
    )
    if result.returncode != 0:
        raise ValueError("--base-sha is not an ancestor of --head-sha")


def require_merge_first_parent(repo: Path, base_sha: str, merge_sha: str) -> None:
    parents = git(repo, "rev-list", "--parents", "-n", "1", merge_sha, text=True).strip().split()
    if len(parents) < 2 or parents[1] != base_sha:
        raise ValueError("--base-sha is not the publication merge commit first parent")


def require_attestation_candidate(value: object, repo: Path, base_sha: str, head_sha: str) -> None:
    if not isinstance(value, dict) or not isinstance(value.get("current"), dict):
        raise ValueError("attestation current section is malformed")
    current = value["current"]
    if current.get("base_sha") != base_sha:
        raise ValueError("attestation base does not match --base-sha")
    if current.get("source_sha") != head_sha:
        raise ValueError("attestation current source does not match --head-sha")
    if current.get("candidate_version") != f"v{checkout_version(repo, head_sha)}":
        raise ValueError("attestation candidate version does not match --head-sha")
