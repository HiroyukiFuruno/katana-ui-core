from __future__ import annotations
import json
import os
import subprocess
import sys
from verification_state_configured_executable_identity import environment_digest, produce
from verification_state_context import (
    AUDITED_WORKFLOW_READER_SOURCES,
)
from verification_state_context_digest import (
    documentation_results_passed,
    git_head,
    reuse_staged_scoped_results,
    tracked_input_manifest,
    workflow_reader_sources,
    worktree_clean,
)
from verification_state_latest_review_state import (
    live_review_flags,
    run_configuration_pipeline,
    run_documentation_pipeline,
    run_scoped_pipeline,
    wait_for_review,
    write_receipt,
)
from verification_state_refreshed_receipt_matches_full_gate import (
    manifest_reuse_mode,
    refresh_documentation_receipt,
    refresh_workflow_receipt,
    validate_refresh_inputs,
    workflow_source_audit_fingerprint,
)
from verification_state_review_receipt_state import metadata_only_trusted_admission, pr_head_sha
from verification_state_valid_manifest import refresh_scoped_receipt, scoped_targets
from verification_state_verify_local_receipt import (
    checkout_matches,
    local_accepted,
    merge_accepted,
    parse_args,
    requires_local_context,
    verify_local_receipt,
)


def run_verification(audited_fingerprint: str) -> int:
    args = parse_args()
    repo = args.repo.resolve()
    receipt = (repo / args.receipt).resolve() if not args.receipt.is_absolute() else args.receipt
    try:
        if args.command == "refresh":
            if not worktree_clean(repo):
                raise ValueError("receipt refresh requires a clean worktree")
            payload = json.loads(receipt.read_text(encoding="utf-8"))
            current = tracked_input_manifest(repo)
            mode = manifest_reuse_mode(payload.get("tracked_input_manifest"), current)
            if mode not in {"configuration", "documentation", "scoped-non-product"}:
                if (
                    payload.get("workflow_source_audit_fingerprint") != audited_fingerprint
                    or workflow_source_audit_fingerprint(repo) != audited_fingerprint
                    or workflow_reader_sources(repo) != AUDITED_WORKFLOW_READER_SOURCES
                ):
                    raise ValueError("refreshable source audit changed; full product verification is required")
                raise ValueError("full product verification is required for this change")
            if mode == "configuration" and (
                payload.get("workflow_source_audit_fingerprint") != workflow_source_audit_fingerprint(repo)
                or workflow_reader_sources(repo) != AUDITED_WORKFLOW_READER_SOURCES
            ):
                raise ValueError("refreshable source audit changed; full product verification is required")
            if mode == "configuration":
                validate_refresh_inputs(payload, current, environment_digest(repo), mode)
                results = run_configuration_pipeline(repo)
                refreshed = refresh_workflow_receipt(
                    payload, current, environment_digest(repo), results,
                )
            elif mode == "documentation":
                validate_refresh_inputs(payload, current, environment_digest(repo), mode)
                results = run_documentation_pipeline(repo)
                refreshed = refresh_documentation_receipt(
                    payload, current, environment_digest(repo), results,
                )
            else:
                target = scoped_targets(payload.get("tracked_input_manifest"), current)
                if target is None:
                    raise ValueError("scoped receipt refresh requires mapped tooling changes")
                results = reuse_staged_scoped_results(repo, payload, target[0], target[1], environment_digest(repo))
                if results is None:
                    results = run_scoped_pipeline(repo, target[1])
                refreshed = refresh_scoped_receipt(
                    payload, current, environment_digest(repo), git_head(repo), workflow_source_audit_fingerprint(repo), results,
                )
            write_receipt(receipt, refreshed)
            print(json.dumps(refreshed, sort_keys=True))
            return 0
        if args.command == "produce":
            payload = produce(repo, receipt)
            print(json.dumps(payload, sort_keys=True))
            return 0 if (
                all(step["exit_code"] == 0 for step in payload["pipeline"])
                and documentation_results_passed(payload["documentation_results"])
            ) else 1
        if args.command == "verify":
            if sum((args.ready, args.full_gate, args.merge)) != 1:
                raise ValueError("verify requires exactly one of --ready, --full-gate, or --merge")
            if args.wait_for_review and not args.full_gate:
                raise ValueError("--wait-for-review is only valid with --full-gate")
            if (args.full_gate or args.merge) and not args.expected_pr_head:
                raise ValueError("--full-gate and --merge require --expected-pr-head")
            if args.metadata_scope and not (args.ready or args.full_gate or args.merge):
                raise ValueError("--metadata-scope requires --ready, --full-gate, or --merge")
        metadata_admitted = False
        if (
            args.command == "verify" and args.metadata_scope and (args.ready or args.full_gate or args.merge)
            and args.repository and args.pr_number and args.expected_pr_head
        ):
            try:
                metadata_admitted = metadata_only_trusted_admission(
                    repo, args.repository, args.pr_number, args.expected_pr_head,
                )
            except (OSError, ValueError, subprocess.CalledProcessError, json.JSONDecodeError):
                metadata_admitted = False
        require_context = requires_local_context(args)
        local = verify_local_receipt(repo, receipt, require_context=require_context)
        if metadata_admitted:
            local["metadata_only_trusted_admission"] = True
        if args.command == "inspect" and (not args.repository or not args.pr_number):
            local["review_complete"] = "unknown"
            local["full_ci_passed"] = "unknown"
            print(json.dumps(local, sort_keys=True))
            return 0
        if args.command == "verify" and not local_accepted(local, require_context=require_context, metadata_admitted=metadata_admitted):
            local.update({"review_complete": "unknown", "full_ci_passed": "unknown", "ready": False, "admit_full_gate": False, "merge": False})
            print(json.dumps(local, sort_keys=True))
            return 1
        if not args.repository or not args.pr_number:
            raise ValueError(f"{args.command} requires --repository and --pr-number")
        head_sha = pr_head_sha(args.repository, args.pr_number)
        if args.expected_pr_head and args.expected_pr_head != head_sha:
            raise ValueError("GitHub PR head SHA does not match --expected-pr-head")
        local["checkout_matches_expected"] = checkout_matches(
            str(local["actual_head_sha"]),
            head_sha,
            os.environ,
        )
        if args.command == "verify" and args.full_gate and not local["checkout_matches_expected"]:
            local.update({"review_complete": "unknown", "full_ci_passed": "unknown", "ready": False, "admit_full_gate": False, "merge": False})
            print(json.dumps(local, sort_keys=True))
            return 1
        review = (
            wait_for_review(args.repository, args.pr_number, head_sha)
            if getattr(args, "wait_for_review", False)
            else live_review_flags(args.repository, args.pr_number, head_sha)
        )
        local.update(review)
        local["review_complete"] = review["review_complete"] is True and review["unresolved_threads"] == 0
        admission = (
            local_accepted(local, require_context=require_context, metadata_admitted=metadata_admitted)
            and local["review_complete"] is True
            and local["checkout_matches_expected"] is True
        )
        local_head_matches_review = local.get("actual_head_sha") == head_sha
        local["ready"] = admission and local_head_matches_review if args.command == "verify" and args.ready else False
        local["admit_full_gate"] = admission if args.command == "verify" and args.full_gate else False
        if args.command == "verify" and args.merge:
            from ci_verification_state import inspect_ci
            ci = inspect_ci(args.repository, args.pr_number, head_sha)
            local["full_ci_passed"] = ci.get("full_ci_passed", False)
            local["merge"] = merge_accepted(local, head_sha, ci, metadata_admitted=metadata_admitted)
        elif args.command == "inspect":
            from ci_verification_state import inspect_ci
            ci = inspect_ci(args.repository, args.pr_number, head_sha)
            local["full_ci_passed"] = ci.get("full_ci_passed", False)
            local["full_ci_evidence"] = ci.get("evidence", [])
            local["merge"] = False
        else:
            local["full_ci_passed"] = "unknown"
            local["merge"] = False
        print(json.dumps(local, sort_keys=True))
        if args.command == "inspect":
            return 0
        if args.merge:
            return 0 if local["merge"] is True else 1
        return 0 if local["ready"] is True or local["admit_full_gate"] is True else 1
    except (OSError, ValueError, subprocess.CalledProcessError, json.JSONDecodeError) as error:
        print(json.dumps({"error": str(error)}, sort_keys=True), file=sys.stderr)
        return 1
