from __future__ import annotations
import argparse
import json
from pathlib import Path
import subprocess
import tempfile
from trusted_metadata_admission_context import ARTIFACT_KIND, METADATA_PATHS, WORKFLOW_PATH
from trusted_metadata_admission_git import (
    api_run,
    authoritative_attestation,
    changed_paths,
    commit,
    ensure_head_available,
    git,
    load_module,
    materialize_candidate_metadata,
    pull_request,
    pull_request_identity,
    write_output,
)
from trusted_metadata_admission_run_checked import (
    attestation,
    parent_full_gate_binding,
    require_authoritative_attestation,
    require_current_parent_binding,
    required_checks,
    trusted_checks,
    trusted_run_binding,
)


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
