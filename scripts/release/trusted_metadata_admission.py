#!/usr/bin/env python3
"""Create metadata-release evidence without executing pull-request code.

This entry point is designed for a ``pull_request_target`` workflow checked out
at the immutable PR base.  Pull-request values are locators only: the GitHub
API, immutable Git objects, and base-owned verifiers establish every binding.
"""

from __future__ import annotations

import argparse
from datetime import datetime, timezone
import importlib.util
import io
import json
from pathlib import Path
import re
import subprocess
import sys
import tarfile
import tempfile
from typing import Any
import zipfile


WORKFLOW_PATH = ".github/workflows/metadata-attestation-admission.yml"
ARTIFACT_KIND = "trusted-release-metadata-attestation"
ARTIFACT_NAME = "kuc-trusted-metadata-attestation"
SHA = re.compile(r"^[0-9a-f]{40,64}$")
DIGEST = re.compile(r"^[0-9a-f]{64}$")
METADATA_PATHS = ("Cargo.toml", "Cargo.lock")


def git(repo: Path, *args: str, text: bool = False) -> str | bytes:
    return subprocess.check_output(("git", "--no-replace-objects", "-C", str(repo), *args), text=text)


def commit(repo: Path, value: str, label: str) -> str:
    resolved = git(repo, "rev-parse", "--verify", f"{value}^{{commit}}", text=True).strip()
    if SHA.fullmatch(resolved) is None:
        raise ValueError(f"{label} must resolve to an immutable commit")
    return resolved


def load_module(filename: str, name: str) -> Any:
    path = Path(__file__).with_name(filename)
    spec = importlib.util.spec_from_file_location(name, path)
    if spec is None or spec.loader is None:
        raise ValueError(f"trusted verifier is unavailable: {filename}")
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


def gh_json(endpoint: str) -> object:
    result = subprocess.run(("gh", "api", endpoint), check=True, capture_output=True, text=True, encoding="utf-8")
    return json.loads(result.stdout)


def api_run(repository: str, run_id: str) -> dict[str, object]:
    if not run_id.isdecimal() or int(run_id) <= 0:
        raise ValueError("workflow run id must be a positive decimal Actions run id")
    value = gh_json(f"repos/{repository}/actions/runs/{run_id}")
    if not isinstance(value, dict):
        raise ValueError("GitHub API workflow run response is malformed")
    return value


def unexpired_artifact_id(value: object, name: str) -> int:
    artifacts = value.get("artifacts") if isinstance(value, dict) else None
    matches = [item for item in artifacts if isinstance(item, dict) and item.get("name") == name and item.get("expired") is False] if isinstance(artifacts, list) else []
    if len(matches) != 1 or not isinstance(matches[0].get("id"), int):
        raise ValueError(f"exactly one non-expired {name} artifact is required")
    return matches[0]["id"]


def authoritative_attestation(repository: str, run_id: str) -> dict[str, object]:
    artifact_id = unexpired_artifact_id(gh_json(f"repos/{repository}/actions/runs/{run_id}/artifacts"), ARTIFACT_NAME)
    with tempfile.TemporaryDirectory(prefix="kuc-trusted-attestation-") as directory:
        archive = Path(directory) / "attestation.zip"
        with archive.open("wb") as output:
            subprocess.run(("gh", "api", f"repos/{repository}/actions/artifacts/{artifact_id}/zip"), check=True, stdout=output)
        with zipfile.ZipFile(archive) as bundle:
            members = [member for member in bundle.namelist() if Path(member).name == "metadata-attestation.json" and not member.endswith("/")]
            if len(members) != 1:
                raise ValueError("trusted attestation artifact must contain exactly one metadata-attestation.json")
            value = json.loads(bundle.read(members[0]).decode("utf-8"))
    if not isinstance(value, dict):
        raise ValueError("trusted attestation artifact root must be an object")
    return value


def pull_request(repository: str, number: int) -> dict[str, object]:
    if number <= 0:
        raise ValueError("pull request number must be positive")
    value = gh_json(f"repos/{repository}/pulls/{number}")
    if not isinstance(value, dict):
        raise ValueError("GitHub API pull request response is malformed")
    return value


def pull_request_identity(
    value: object, repository: str, number: int, base_sha: str, head_sha: str, head_ref: str,
) -> None:
    if not isinstance(value, dict):
        raise ValueError("GitHub API pull request response is malformed")
    base, head = value.get("base"), value.get("head")
    head_repo = head.get("repo") if isinstance(head, dict) else None
    if (
        value.get("number") != number
        or not isinstance(base, dict)
        or base.get("ref") != "master"
        or base.get("sha") != base_sha
        or not isinstance(head, dict)
        or head.get("sha") != head_sha
        or head.get("ref") != head_ref
        or not isinstance(head_repo, dict)
        or head_repo.get("full_name") != repository
    ):
        raise ValueError("pull request identity does not match immutable admission inputs")


def ensure_head_available(repo: Path, head_sha: str) -> None:
    if SHA.fullmatch(head_sha) is None:
        raise ValueError("pull request head SHA is invalid")
    present = subprocess.run(
        ("git", "--no-replace-objects", "-C", str(repo), "cat-file", "-e", f"{head_sha}^{{commit}}"),
        check=False,
        capture_output=True,
    )
    if present.returncode == 0:
        return
    fetched = subprocess.run(
        ("git", "--no-replace-objects", "-C", str(repo), "fetch", "--no-tags", "origin", head_sha),
        check=False,
        capture_output=True,
    )
    if fetched.returncode != 0:
        raise ValueError("pull request head commit is unavailable")
    commit(repo, head_sha, "pull request head SHA")


def safe_extract_base_tree(repo: Path, base_sha: str, destination: Path) -> None:
    archive = git(repo, "archive", "--format=tar", base_sha)
    assert isinstance(archive, bytes)
    with tarfile.open(fileobj=io.BytesIO(archive), mode="r:") as bundle:
        for member in bundle.getmembers():
            path = Path(member.name)
            if path.is_absolute() or ".." in path.parts or not (member.isfile() or member.isdir()):
                raise ValueError("base archive contains an unsafe entry")
        bundle.extractall(destination, filter="data")


def materialize_candidate_metadata(repo: Path, base_sha: str, head_sha: str, destination: Path) -> None:
    safe_extract_base_tree(repo, base_sha, destination)
    for path in METADATA_PATHS:
        source = git(repo, "show", f"{head_sha}:{path}")
        assert isinstance(source, bytes)
        target = destination / path
        if not target.is_file():
            raise ValueError(f"base archive is missing required metadata path: {path}")
        target.write_bytes(source)


def changed_paths(evidence: Any, repo: Path, base_sha: str, head_sha: str) -> frozenset[str]:
    base = evidence.tree_blobs(repo, base_sha)
    head = evidence.tree_blobs(repo, head_sha)
    return frozenset(path for path in set(base) | set(head) if base.get(path) != head.get(path))


def write_output(path: Path, applicable: bool, reason: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(
        f"metadata_applicable={'true' if applicable else 'false'}\nmetadata_reason={reason}\n",
        encoding="utf-8",
    )


def run_checked(name: str, command: tuple[str, ...], cwd: Path) -> dict[str, object]:
    result = subprocess.run(command, cwd=cwd, check=False, capture_output=True, text=True)
    if result.returncode != 0:
        raise ValueError(f"required trusted check failed: {name}: {(result.stdout + result.stderr).strip()}")
    return {"name": name, "exit_code": 0}


def trusted_checks(workspace: Path, head_ref: str) -> list[dict[str, object]]:
    commands = (
        ("resolve-release-version", ("bash", str(workspace / "scripts/release/resolve-release-version.sh"), "pull_request", "", head_ref)),
        ("cargo-metadata-locked", ("cargo", "metadata", "--locked", "--format-version", "1", "--no-deps")),
        ("cargo-package", ("cargo", "package", "--workspace", "--locked", "--allow-dirty")),
        ("cargo-publish-dry-run", ("cargo", "publish", "--dry-run", "-p", "katana-ui-core", "--locked", "--allow-dirty")),
    )
    checks = [run_checked(name, command, workspace) for name, command in commands]
    checks.insert(1, {"name": "metadata-scoped-validation", "exit_code": 0})
    return checks


def attestation(
    repository: str, number: int, base_sha: str, head_sha: str, head_ref: str, workflow_sha: str,
    run_id: str, checks: list[dict[str, object]], base_digest: str, head_digest: str,
    parent_full_gate: dict[str, object],
) -> dict[str, object]:
    if not run_id.isdecimal() or int(run_id) <= 0:
        raise ValueError("workflow run id must be a positive decimal Actions run id")
    if base_digest != head_digest:
        raise ValueError("metadata candidate changes the semantic product digest")
    return {
        "schema_version": 1,
        "kind": ARTIFACT_KIND,
        "repository": repository,
        "trusted_workflow": {"path": WORKFLOW_PATH, "source_sha": workflow_sha, "run_id": run_id},
        "pull_request": {
            "number": number,
            "base_sha": base_sha,
            "head_sha": head_sha,
            "head_ref": head_ref,
            "head_repository": repository,
        },
        "parent_full_gate": parent_full_gate,
        "semantic_product_digest": head_digest,
        "checks": checks,
    }


def parent_full_gate_binding(parent: object, run: object, semantic_digest: str) -> dict[str, object]:
    if not isinstance(parent, dict) or not isinstance(run, dict):
        raise ValueError("trusted parent full-gate evidence is missing")
    source_sha, run_id = parent.get("source_sha"), parent.get("run_id")
    if (
        not isinstance(source_sha, str)
        or SHA.fullmatch(source_sha) is None
        or not isinstance(run_id, (str, int))
        or str(run.get("id")) != str(run_id)
        or run.get("head_sha") != source_sha
        or not isinstance(parent.get("content_digest"), str)
        or DIGEST.fullmatch(parent["content_digest"]) is None
        or DIGEST.fullmatch(semantic_digest) is None
    ):
        raise ValueError("trusted parent full-gate evidence is invalid")
    return {
        "run_id": run_id,
        "source_sha": source_sha,
        "tested_sha": parent.get("tested_sha"),
        "content_digest": parent["content_digest"],
        "expires_at": parent.get("expires_at"),
        "semantic_product_digest": semantic_digest,
    }


def parse_time(value: object) -> datetime:
    if not isinstance(value, str):
        raise ValueError("parent full-gate evidence expiration is missing")
    try:
        parsed = datetime.fromisoformat(value.replace("Z", "+00:00"))
    except ValueError as error:
        raise ValueError("parent full-gate evidence expiration is invalid") from error
    if parsed.tzinfo is None:
        raise ValueError("parent full-gate evidence expiration has no timezone")
    return parsed


def require_authoritative_attestation(submitted: object, authoritative: object) -> dict[str, object]:
    if not isinstance(submitted, dict) or not isinstance(authoritative, dict) or submitted != authoritative:
        raise ValueError("submitted trusted attestation does not exactly match the Actions artifact")
    return authoritative


def require_current_parent_binding(parent: object, expected: object, now: datetime | None = None) -> None:
    if parent != expected:
        raise ValueError("trusted parent full-gate evidence does not match the artifact")
    if now is None:
        now = datetime.now(timezone.utc)
    if not isinstance(parent, dict) or parse_time(parent.get("expires_at")) <= now:
        raise ValueError("trusted parent full-gate evidence is stale")


def required_checks(value: object) -> bool:
    names = (
        "resolve-release-version",
        "metadata-scoped-validation",
        "cargo-metadata-locked",
        "cargo-package",
        "cargo-publish-dry-run",
    )
    return isinstance(value, list) and value == [{"name": name, "exit_code": 0} for name in names]


def trusted_run_binding(run: object, repository: str, run_id: object, head_ref: str, head_sha: str) -> None:
    """artifactを不変のbase管理admission workflow runへ束縛する。

    Actions run APIのhead metadataはPR candidateを、artifact内の
    trusted_workflow.source_shaはbase側の実行revisionを束縛する。両方と
    最新のPR APIを照合してexactなbase/head bindingを検証する。
    """
    owner = run.get("repository") if isinstance(run, dict) else None
    if (
        not isinstance(run, dict)
        or not isinstance(head_ref, str)
        or not head_ref.startswith("release/v")
        or str(run.get("id")) != str(run_id)
        or run.get("event") != "pull_request_target"
        or run.get("head_sha") != head_sha
        or run.get("head_branch") != head_ref
        or run.get("path") != WORKFLOW_PATH
        or not isinstance(owner, dict)
        or owner.get("full_name") != repository
        or run.get("status") != "completed"
        or run.get("conclusion") != "success"
    ):
        raise ValueError("trusted workflow run is not bound to the immutable base and pull request")


def publication_pull_request_identity(value: object, repository: str, number: int, head_ref: str, head_sha: str, merge_sha: str) -> None:
    base = value.get("base") if isinstance(value, dict) else None
    head = value.get("head") if isinstance(value, dict) else None
    owner = head.get("repo") if isinstance(head, dict) else None
    if (
        not isinstance(value, dict)
        or value.get("number") != number
        or value.get("merged") is not True
        or value.get("merge_commit_sha") != merge_sha
        or not isinstance(base, dict)
        or base.get("ref") != "master"
        or not isinstance(head, dict)
        or head.get("ref") != head_ref
        or head.get("sha") != head_sha
        or not isinstance(owner, dict)
        or owner.get("full_name") != repository
    ):
        raise ValueError("published pull request identity is not trusted")


def require_publication_tree(repo: Path, base_sha: str, head_sha: str, merge_sha: str) -> None:
    ancestor = subprocess.run(("git", "--no-replace-objects", "-C", str(repo), "merge-base", "--is-ancestor", base_sha, head_sha), check=False, capture_output=True)
    if ancestor.returncode != 0:
        raise ValueError("publication base is not an ancestor of the attested head")
    parents = git(repo, "rev-list", "--parents", "-n", "1", merge_sha, text=True).strip().split()
    if len(parents) < 2 or parents[1] != base_sha:
        raise ValueError("publication merge commit does not retain the attested base parent")
    head_tree = git(repo, "rev-parse", "--verify", f"{head_sha}^{{tree}}", text=True).strip()
    merge_tree = git(repo, "rev-parse", "--verify", f"{merge_sha}^{{tree}}", text=True).strip()
    if head_tree != merge_tree:
        raise ValueError("publication tree does not match the attested head")


def attest(args: argparse.Namespace) -> int:
    repo = args.repo.resolve()
    base_sha = commit(repo, args.base_sha, "pull request base SHA")
    if args.workflow_sha != base_sha:
        raise ValueError("workflow source SHA must equal the pull request base SHA")
    if git(repo, "rev-parse", "HEAD", text=True).strip() != base_sha:
        raise ValueError("trusted checkout does not equal the pull request base SHA")
    ensure_head_available(repo, args.head_sha)
    head_sha = commit(repo, args.head_sha, "pull request head SHA")
    pull_request_identity(pull_request(args.repository, args.pr_number), args.repository, args.pr_number, base_sha, head_sha, args.head_ref)
    evidence = load_module("metadata_evidence.py", "kuc_trusted_metadata_evidence")
    if changed_paths(evidence, repo, base_sha, head_sha) != frozenset(METADATA_PATHS):
        write_output(args.github_output, False, "non-metadata")
        return 0
    scope = load_module("validation_scope.py", "kuc_trusted_metadata_scope")
    failures = evidence.metadata_only_failures(repo, base_sha, head_sha)
    if failures:
        raise ValueError("metadata-only delta is rejected: " + "; ".join(failures))
    if scope.scope(repo, base_sha, head_sha) != "release-metadata":
        raise ValueError("trusted scope did not classify the candidate as release-metadata")
    pipeline = load_module("metadata_pipeline.py", "kuc_trusted_metadata_pipeline")
    parent, parent_run = pipeline.parent_evidence(repo, args.repository, base_sha)
    with tempfile.TemporaryDirectory(prefix="kuc-trusted-metadata-") as directory:
        workspace = Path(directory)
        materialize_candidate_metadata(repo, base_sha, head_sha, workspace)
        checks = trusted_checks(workspace, args.head_ref)
    base_digest = pipeline.semantic_digest(repo, base_sha)
    head_digest = pipeline.semantic_digest(repo, head_sha)
    if not isinstance(parent_run, dict) or not isinstance(parent_run.get("head_sha"), str):
        raise ValueError("trusted parent full-gate evidence is invalid")
    parent_binding = parent_full_gate_binding(parent, parent_run, pipeline.semantic_digest(repo, parent_run["head_sha"]))
    if parent_binding["semantic_product_digest"] != base_digest:
        raise ValueError("parent full-gate evidence does not match the pull request base tree")
    value = attestation(
        args.repository, args.pr_number, base_sha, head_sha, args.head_ref, args.workflow_sha,
        args.run_id, checks, base_digest, head_digest, parent_binding,
    )
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    write_output(args.github_output, True, "metadata-attested")
    return 0


def verify_publication(args: argparse.Namespace) -> int:
    repo = args.repo.resolve()
    base_sha = commit(repo, args.base_sha, "publication base SHA")
    head_sha = commit(repo, args.head_sha, "publication head SHA")
    merge_sha = commit(repo, args.merge_sha, "publication merge SHA")
    if git(repo, "rev-parse", "HEAD", text=True).strip() != merge_sha:
        raise ValueError("consumer checkout does not equal the publication merge SHA")
    submitted = json.loads(args.attestation.read_text(encoding="utf-8"))
    if not isinstance(submitted, dict):
        raise ValueError("submitted trusted attestation root must be an object")
    trusted, pr, parent = submitted.get("trusted_workflow"), submitted.get("pull_request"), submitted.get("parent_full_gate")
    if (
        submitted.get("schema_version") != 1
        or submitted.get("kind") != ARTIFACT_KIND
        or submitted.get("repository") != args.repository
        or not isinstance(trusted, dict)
        or not isinstance(pr, dict)
        or not isinstance(parent, dict)
        or pr.get("number") != args.pr_number
        or pr.get("base_sha") != base_sha
        or pr.get("head_sha") != head_sha
        or pr.get("head_repository") != args.repository
        or trusted.get("path") != WORKFLOW_PATH
        or trusted.get("source_sha") != base_sha
        or not required_checks(submitted.get("checks"))
    ):
        raise ValueError("submitted trusted attestation identity is invalid")
    run_id = trusted.get("run_id")
    if not isinstance(run_id, (str, int)):
        raise ValueError("trusted attestation workflow run id is invalid")
    authoritative = require_authoritative_attestation(submitted, authoritative_attestation(args.repository, str(run_id)))
    trusted_run_binding(api_run(args.repository, str(run_id)), args.repository, run_id, pr.get("head_ref"), head_sha)
    publication_pull_request_identity(pull_request(args.repository, args.pr_number), args.repository, args.pr_number, pr.get("head_ref"), head_sha, merge_sha)
    require_publication_tree(repo, base_sha, head_sha, merge_sha)
    pipeline = load_module("metadata_pipeline.py", "kuc_trusted_consumer_pipeline")
    parent_id = parent.get("run_id")
    if not isinstance(parent_id, (str, int)):
        raise ValueError("trusted parent full-gate run id is invalid")
    verified_parent, parent_run = pipeline.parent_evidence(repo, args.repository, base_sha, str(parent_id))
    if not isinstance(parent_run, dict) or not isinstance(parent_run.get("head_sha"), str):
        raise ValueError("verified parent full-gate run is invalid")
    expected_parent = parent_full_gate_binding(verified_parent, parent_run, pipeline.semantic_digest(repo, parent_run["head_sha"]))
    require_current_parent_binding(parent, expected_parent)
    if submitted.get("semantic_product_digest") != pipeline.semantic_digest(repo, head_sha):
        raise ValueError("trusted attestation semantic product digest does not match the publication head")
    return 0


def verify_admission(args: argparse.Namespace) -> int:
    """PR merge前にbase管理admissionのidentityだけを検証する。"""
    base_sha = commit(args.repo, args.base_sha, "admission base SHA")
    head_sha = commit(args.repo, args.head_sha, "admission head SHA")
    submitted = json.loads(args.attestation.read_text(encoding="utf-8"))
    if not isinstance(submitted, dict):
        raise ValueError("submitted trusted attestation root must be an object")
    trusted, pr, parent = submitted.get("trusted_workflow"), submitted.get("pull_request"), submitted.get("parent_full_gate")
    if (
        submitted.get("schema_version") != 1
        or submitted.get("kind") != ARTIFACT_KIND
        or submitted.get("repository") != args.repository
        or not isinstance(trusted, dict)
        or trusted.get("path") != WORKFLOW_PATH
        or trusted.get("source_sha") != base_sha
        or str(trusted.get("run_id")) != str(args.run_id)
        or not isinstance(pr, dict)
        or pr.get("number") != args.pr_number
        or pr.get("base_sha") != base_sha
        or pr.get("head_sha") != head_sha
        or pr.get("head_ref") != args.head_ref
        or pr.get("head_repository") != args.repository
        or not isinstance(parent, dict)
        or not isinstance(parent.get("source_sha"), str)
        or SHA.fullmatch(parent["source_sha"]) is None
        or not isinstance(parent.get("semantic_product_digest"), str)
        or DIGEST.fullmatch(parent["semantic_product_digest"]) is None
        or not isinstance(submitted.get("semantic_product_digest"), str)
        or DIGEST.fullmatch(submitted["semantic_product_digest"]) is None
        or not required_checks(submitted.get("checks"))
    ):
        raise ValueError("admission attestation identity is invalid")
    pipeline = load_module("metadata_pipeline.py", "kuc_trusted_admission_pipeline")
    parent_id = parent.get("run_id")
    if not isinstance(parent_id, (str, int)):
        raise ValueError("admission parent full-gate run id is invalid")
    verified_parent, parent_run = pipeline.parent_evidence(args.repo, args.repository, base_sha, str(parent_id))
    if not isinstance(parent_run, dict) or not isinstance(parent_run.get("head_sha"), str):
        raise ValueError("admission verified parent full-gate run is invalid")
    expected_parent = parent_full_gate_binding(
        verified_parent, parent_run, pipeline.semantic_digest(args.repo, parent_run["head_sha"])
    )
    require_current_parent_binding(parent, expected_parent)
    if (
        submitted["semantic_product_digest"] != pipeline.semantic_digest(args.repo, head_sha)
        or parent["semantic_product_digest"] != expected_parent["semantic_product_digest"]
    ):
        raise ValueError("admission semantic product digest does not match the base/head trees")
    trusted_run_binding(api_run(args.repository, str(args.run_id)), args.repository, args.run_id, args.head_ref, head_sha)
    pull_request_identity(pull_request(args.repository, args.pr_number), args.repository, args.pr_number, base_sha, head_sha, args.head_ref)
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    attest_parser = sub.add_parser("attest")
    attest_parser.add_argument("--repo", type=Path, required=True)
    attest_parser.add_argument("--repository", required=True)
    attest_parser.add_argument("--pr-number", type=int, required=True)
    attest_parser.add_argument("--base-sha", required=True)
    attest_parser.add_argument("--head-sha", required=True)
    attest_parser.add_argument("--head-ref", required=True)
    attest_parser.add_argument("--workflow-sha", required=True)
    attest_parser.add_argument("--run-id", required=True)
    attest_parser.add_argument("--output", type=Path, required=True)
    attest_parser.add_argument("--github-output", type=Path, required=True)
    verify_parser = sub.add_parser("verify-publication")
    verify_parser.add_argument("--repo", type=Path, required=True)
    verify_parser.add_argument("--repository", required=True)
    verify_parser.add_argument("--pr-number", type=int, required=True)
    verify_parser.add_argument("--base-sha", required=True)
    verify_parser.add_argument("--head-sha", required=True)
    verify_parser.add_argument("--merge-sha", required=True)
    verify_parser.add_argument("--attestation", type=Path, required=True)
    admission_parser = sub.add_parser("verify-admission")
    admission_parser.add_argument("--repo", type=Path, required=True)
    admission_parser.add_argument("--repository", required=True)
    admission_parser.add_argument("--pr-number", type=int, required=True)
    admission_parser.add_argument("--base-sha", required=True)
    admission_parser.add_argument("--head-sha", required=True)
    admission_parser.add_argument("--head-ref", required=True)
    admission_parser.add_argument("--run-id", required=True)
    admission_parser.add_argument("--attestation", type=Path, required=True)
    args = parser.parse_args(argv)
    try:
        if args.command == "attest":
            return attest(args)
        if args.command == "verify-admission":
            return verify_admission(args)
        return verify_publication(args)
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError, json.JSONDecodeError, tarfile.TarError, zipfile.BadZipFile) as error:
        print(f"trusted metadata admission rejected: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
