from __future__ import annotations
import os
import subprocess
import time
from pathlib import Path
from typing import Any
from .matrix_result_summary import full_sweep_contract_failures
from .operate_required_operation import state_rows
from .parse_modal_summary import operate
from .trace_matches import result_summary
from .window_names import activate_storybook_window, read_rows, wait_for_window


def full_sweep_result_summary(
    page: str,
    operation: str,
    rows_after_operation: list[dict[str, Any]],
    scenarios: list[dict[str, Any]],
) -> dict[str, Any]:
    failures = full_sweep_contract_failures(page, operation, rows_after_operation, scenarios)
    last = rows_after_operation[-1] if rows_after_operation else {}
    return {
        "page": page,
        "operation": operation,
        "ok": not failures,
        "reason": "native_required_operation_matched"
        if not failures
        else "; ".join(failures),
        "audit_scenarios": [
            {
                "operation": scenario.get("operation"),
                "action": scenario.get("action"),
                "event": scenario.get("event"),
                "state": scenario.get("state"),
                "body_pixel_diff": scenario.get("body_pixel_diff"),
            }
            for scenario in scenarios
        ],
        "last": {
            key: last.get(key)
            for key in [
                "frame",
                "action_count",
                "settings_revision",
                "last_action",
                "last_event",
                "state_label",
                "text_selection_active",
                "clipboard_text_len",
                "progress_percent",
                "progress_segment_x",
                "progress_segment_width",
                "checkbox_0_checked",
                "checkbox_1_checked",
                "checkbox_focused_index",
                "checkbox_hovered_index",
            ]
        },
        "state_tail": [
            {
                key: row.get(key)
                for key in [
                    "frame",
                    "action_count",
                    "settings_revision",
                    "last_action",
                    "last_event",
                    "state_label",
                    "text_selection_active",
                    "clipboard_text_len",
                    "progress_percent",
                    "progress_segment_x",
                    "progress_segment_width",
                    "checkbox_0_checked",
                    "checkbox_1_checked",
                    "checkbox_focused_index",
                    "checkbox_hovered_index",
                ]
            }
            for row in state_rows(rows_after_operation)[-3:]
        ],
    }


def probe_page(
    root: Path,
    binary: Path,
    helper: Path,
    output_dir: Path,
    frames: str,
    page: str,
) -> dict[str, Any]:
    trace_path = output_dir / f"{page}.jsonl"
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
            return {"page": page, "ok": False, "reason": "window_or_trace_not_ready"}
        activate_storybook_window(root)
        operate(root, helper, page, bounds, first)
        time.sleep(0.5)
        return result_summary(page, read_rows(trace_path))
    finally:
        if proc.poll() is None:
            proc.terminate()
            try:
                proc.wait(timeout=2)
            except subprocess.TimeoutExpired:
                proc.kill()
