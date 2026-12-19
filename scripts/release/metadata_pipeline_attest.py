from __future__ import annotations
import argparse
from datetime import datetime, timezone
import json
from pathlib import Path
import subprocess
import sys
import zipfile
from metadata_pipeline_context import SHA
from metadata_pipeline_load_module import (
    api_run,
    authoritative_current_attestation,
    commit,
    git,
    load_module,
    require_authoritative_attestation,
    trusted_run,
)
from metadata_pipeline_parent_evidence import (
    parent_evidence,
    require_ancestor,
    require_attestation_candidate,
    require_merge_first_parent,
    require_publication_tree,
    run_checks,
)
from metadata_pipeline_replace_once import checkout_version, semantic_digest


def attest(args: argparse.Namespace) -> int:
    repo = args.repo.resolve()
    base_sha, head_sha = commit(repo, args.base_sha, "base SHA"), commit(repo, args.head_sha, "head SHA")
    if git(repo, "rev-parse", "HEAD", text=True).strip() != head_sha:
        raise ValueError("current checkout does not equal --head-sha")
    require_ancestor(repo, base_sha, head_sha)
    parent, _ = parent_evidence(repo, args.repository, base_sha, args.parent_run_id)
    checks = run_checks(repo, base_sha, head_sha, args.head_ref)
    current = api_run(args.repository, args.run_id)
    trusted_run(current, args.repository, head_sha, args.head_ref, successful=False)
    attestation = load_module("metadata_attestation.py", "kuc_metadata_attestation")
    value = attestation.build_attestation(parent, semantic_digest(repo, base_sha), head_sha, args.run_id, semantic_digest(repo, head_sha), f"v{checkout_version(repo, head_sha)}", checks)
    current_section = value.get("current")
    if not isinstance(current_section, dict):
        raise ValueError("metadata attestation builder returned an invalid current section")
    current_section["base_sha"] = base_sha
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    return 0


def verify_publication(args: argparse.Namespace) -> int:
    repo = args.repo.resolve()
    base_sha, head_sha = commit(repo, args.base_sha, "base SHA"), commit(repo, args.head_sha, "head SHA")
    merge_sha = commit(repo, args.merge_sha, "merge SHA")
    if git(repo, "rev-parse", "HEAD", text=True).strip() != merge_sha:
        raise ValueError("current checkout does not equal --merge-sha")
    require_ancestor(repo, base_sha, head_sha)
    require_merge_first_parent(repo, base_sha, merge_sha)
    require_publication_tree(repo, head_sha, merge_sha)
    value = json.loads(args.attestation.read_text(encoding="utf-8"))
    if not isinstance(value, dict):
        raise ValueError("attestation root must be an object")
    parent, current = value.get("parent"), value.get("current")
    if not isinstance(parent, dict) or not isinstance(current, dict):
        raise ValueError("attestation is malformed")
    require_attestation_candidate(value, repo, base_sha, head_sha)
    parent_run_id, current_run_id = parent.get("run_id"), current.get("run_id")
    if not isinstance(parent_run_id, (str, int)) or not isinstance(current_run_id, (str, int)):
        raise ValueError("attestation run ids are missing")
    value = require_authoritative_attestation(
        value, authoritative_current_attestation(args.repository, str(current_run_id)),
    )
    parent, current = value["parent"], value["current"]
    assert isinstance(parent, dict) and isinstance(current, dict)
    parent_run_id, current_run_id = parent["run_id"], current["run_id"]
    parent_value, parent_run = parent_evidence(repo, args.repository, base_sha, str(parent_run_id))
    current_run = api_run(args.repository, str(current_run_id))
    verifier = load_module("metadata_attestation.py", "kuc_metadata_attestation_verify")
    reusable = load_module("verify-reusable-release-evidence.py", "kuc_reusable_evidence_verify")
    parent_source = parent_run.get("head_sha")
    if not isinstance(parent_source, str) or SHA.fullmatch(parent_source) is None:
        raise ValueError("verified parent preflight source SHA is missing")
    failures = verifier.verify_attestation(value, parent_value, parent_run, reusable.content_digest_at_revision(repo, parent_source), parent_source, semantic_digest(repo, parent_source), current_run, args.repository, semantic_digest(repo, head_sha), datetime.now(timezone.utc))
    if failures:
        raise ValueError("publication metadata evidence is rejected: " + "; ".join(failures))
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    attest_parser = sub.add_parser("attest")
    attest_parser.add_argument("--repo", type=Path, required=True)
    attest_parser.add_argument("--base-sha", required=True)
    attest_parser.add_argument("--head-sha", required=True)
    attest_parser.add_argument("--head-ref", required=True)
    attest_parser.add_argument("--repository", required=True)
    attest_parser.add_argument("--run-id", required=True)
    attest_parser.add_argument("--parent-run-id")
    attest_parser.add_argument("--output", type=Path, required=True)
    publication_parser = sub.add_parser("verify-publication")
    publication_parser.add_argument("--repo", type=Path, required=True)
    publication_parser.add_argument("--base-sha", required=True)
    publication_parser.add_argument("--head-sha", required=True)
    publication_parser.add_argument("--merge-sha", required=True)
    publication_parser.add_argument("--repository", required=True)
    publication_parser.add_argument("--attestation", type=Path, required=True)
    args = parser.parse_args(argv)
    try:
        return attest(args) if args.command == "attest" else verify_publication(args)
    except (OSError, ValueError, subprocess.CalledProcessError, json.JSONDecodeError, zipfile.BadZipFile) as error:
        print(f"metadata pipeline rejected: {error}", file=sys.stderr)
        return 1
