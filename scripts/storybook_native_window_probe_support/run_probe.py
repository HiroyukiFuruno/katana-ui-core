from __future__ import annotations
from typing import Any
import argparse
import json
from .full_sweep_result_summary import probe_page
from .matrix_result_summary import passed_audit_scenarios_by_operation
from .parse_args import ensure_binary, ensure_helper, manifest_pages, require_macos, resolve
from .probe_matrix_check_with_retries import (
    probe_full_sweep_check,
    probe_matrix_check_with_retries,
    selected_full_sweep_checks,
    selected_matrix_checks,
)


def run_probe(args: argparse.Namespace) -> int:
    require_macos()
    root = args.root.resolve()
    manifest_path = resolve(root, args.manifest)
    output_dir = resolve(root, args.output_dir)
    helper_dir = resolve(root, args.helper_dir)
    binary = resolve(root, args.binary)
    output_dir.mkdir(parents=True, exist_ok=True)
    helper = ensure_helper(root, helper_dir)
    ensure_binary(root, binary, args.skip_build)
    if args.full_sweep:
        manifest = json.loads(manifest_path.read_text())
        audit_scenarios = passed_audit_scenarios_by_operation(resolve(root, args.audit))
        selected_checks = selected_full_sweep_checks(manifest, args.pages)
        results: list[dict[str, Any]] = []
        for index, (page, operation) in enumerate(selected_checks, 1):
            result = probe_full_sweep_check(
                root,
                binary,
                helper,
                output_dir,
                args.frames,
                page,
                operation,
                audit_scenarios,
            )
            results.append(result)
            status = "ok" if result.get("ok") else "FAIL"
            reason = result.get("reason", "unknown")
            print(
                f"{index:03d}/{len(selected_checks):03d} {status} {page}:{operation} {reason}",
                flush=True,
            )
        summary_path = output_dir / "summary.json"
        summary_path.write_text(json.dumps(results, ensure_ascii=False, indent=2))
        failures = [result for result in results if not result.get("ok")]
        print(
            f"summary ok={len(results) - len(failures)} fail={len(failures)} path={summary_path}"
        )
        for failure in failures:
            print(
                f"FAIL {failure.get('page')}:{failure.get('operation')}: "
                f"{failure.get('reason')} {failure.get('last')}"
            )
        return 1 if failures else 0
    if args.matrix:
        selected_checks = selected_matrix_checks(args.pages)
        results: list[dict[str, Any]] = []
        for index, (page, check) in enumerate(selected_checks, 1):
            result = probe_matrix_check_with_retries(
                root,
                binary,
                helper,
                output_dir,
                args.frames,
                page,
                check,
            )
            results.append(result)
            status = "ok" if result.get("ok") else "FAIL"
            reason = result.get("reason", "unknown")
            print(
                f"{index:02d}/{len(selected_checks):02d} {status} {page}:{check} {reason}",
                flush=True,
            )
        summary_path = output_dir / "summary.json"
        summary_path.write_text(json.dumps(results, ensure_ascii=False, indent=2))
        failures = [result for result in results if not result.get("ok")]
        print(
            f"summary ok={len(results) - len(failures)} fail={len(failures)} path={summary_path}"
        )
        for failure in failures:
            print(
                f"FAIL {failure.get('page')}:{failure.get('check')}: "
                f"{failure.get('reason')} {failure.get('last')}"
            )
        return 1 if failures else 0
    selected_pages = args.pages or manifest_pages(manifest_path)
    results: list[dict[str, Any]] = []
    for index, page in enumerate(selected_pages, 1):
        result = probe_page(root, binary, helper, output_dir, args.frames, page)
        results.append(result)
        status = "ok" if result.get("ok") else "FAIL"
        reason = result.get("reason", "unknown")
        print(f"{index:02d}/{len(selected_pages):02d} {status} {page} {reason}", flush=True)
    summary_path = output_dir / "summary.json"
    summary_path.write_text(json.dumps(results, ensure_ascii=False, indent=2))
    failures = [result for result in results if not result.get("ok")]
    print(f"summary ok={len(results) - len(failures)} fail={len(failures)} path={summary_path}")
    for failure in failures:
        print(f"FAIL {failure.get('page')}: {failure.get('reason')} {failure.get('last')}")
    return 1 if failures else 0
