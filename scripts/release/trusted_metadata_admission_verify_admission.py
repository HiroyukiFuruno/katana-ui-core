from __future__ import annotations
import argparse
import json
from pathlib import Path
import subprocess
import sys
import tarfile
import zipfile
from trusted_metadata_admission_context import ARTIFACT_KIND, DIGEST, SHA, WORKFLOW_PATH
from trusted_metadata_admission_git import (
    api_run,
    commit,
    load_module,
    pull_request,
    pull_request_identity,
)
from trusted_metadata_admission_publication_pull_request_identity import attest, verify_publication
from trusted_metadata_admission_run_checked import (
    parent_full_gate_binding,
    require_current_parent_binding,
    required_checks,
    trusted_run_binding,
)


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
