from __future__ import annotations
import os
import subprocess
import time
from pathlib import Path
from typing import Any
from .full_sweep_matrix_checks import FULL_SWEEP_MATRIX_CHECKS
from .full_sweep_result_summary import full_sweep_result_summary
from .operate_required_operation import operate_required_operation
from .parse_args import manifest_entries, required_operations_for_manifest_entry
from .probe_modal_window_check import probe_matrix_check
from .titlebar_fallback import MATRIX_SCENARIOS
from .window_names import activate_storybook_window, read_rows, wait_for_window


def probe_matrix_check_with_retries(
    root: Path,
    binary: Path,
    helper: Path,
    output_dir: Path,
    frames: str,
    page: str,
    check: str,
    attempts: int = 3,
) -> dict[str, Any]:
    last_result: dict[str, Any] = {}
    for attempt in range(1, attempts + 1):
        result = probe_matrix_check(root, binary, helper, output_dir, frames, page, check)
        result["attempt"] = attempt
        last_result = result
        if result.get("ok"):
            return result
        time.sleep(0.35)
    last_result["attempts"] = attempts
    return last_result


def probe_full_sweep_check(
    root: Path,
    binary: Path,
    helper: Path,
    output_dir: Path,
    frames: str,
    page: str,
    operation: str,
    audit_scenarios: dict[tuple[str, str], list[dict[str, Any]]],
) -> dict[str, Any]:
    matrix_checks = FULL_SWEEP_MATRIX_CHECKS.get((page, operation), [])
    if matrix_checks:
        child_results = [
            probe_matrix_check_with_retries(root, binary, helper, output_dir, frames, page, check)
            for check in matrix_checks
        ]
        failures = [result for result in child_results if not result.get("ok")]
        return {
            "page": page,
            "operation": operation,
            "ok": not failures,
            "reason": "native_matrix_operation_matched"
            if not failures
            else "; ".join(
                f"{result.get('check')}: {result.get('reason')}" for result in failures
            ),
            "checks": child_results,
        }

    trace_path = output_dir / f"{page}--{operation}.jsonl"
    if trace_path.exists():
        trace_path.unlink()
    env = os.environ.copy()
    env["KUC_STORYBOOK_MOUSE_TRACE"] = str(trace_path)
    env["KUC_STORYBOOK_SCALE"] = "1"
    proc = subprocess.Popen(
        [str(binary), "--open-window", frames, page],
        cwd=root,
        env=env,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
    )
    try:
        bounds, first = wait_for_window(root, trace_path)
        if not bounds or not first:
            return {
                "page": page,
                "operation": operation,
                "ok": False,
                "reason": "window_or_trace_not_ready",
            }
        activate_storybook_window(root)
        before_rows = read_rows(trace_path)
        operate_required_operation(root, helper, page, operation, bounds, first)
        time.sleep(0.55)
        rows = read_rows(trace_path)
        rows_after_operation = rows[len(before_rows) :]
        return full_sweep_result_summary(
            page,
            operation,
            rows_after_operation,
            audit_scenarios.get((page, operation), []),
        )
    finally:
        if proc.poll() is None:
            proc.terminate()
            try:
                proc.wait(timeout=2)
            except subprocess.TimeoutExpired:
                proc.kill()


def selected_matrix_checks(pages: list[str]) -> list[tuple[str, str]]:
    selected_pages = pages or sorted(MATRIX_SCENARIOS)
    checks: list[tuple[str, str]] = []
    for page in selected_pages:
        for check in MATRIX_SCENARIOS.get(page, []):
            checks.append((page, check))
    return checks


def selected_full_sweep_checks(
    manifest: dict[str, Any],
    pages: list[str],
) -> list[tuple[str, str]]:
    selected_pages = set(pages) if pages else None
    checks: list[tuple[str, str]] = []
    for entry in manifest_entries(manifest):
        page = entry["page"]
        if selected_pages is not None and page not in selected_pages:
            continue
        for operation in required_operations_for_manifest_entry(manifest, entry):
            checks.append((page, operation))
    return checks
