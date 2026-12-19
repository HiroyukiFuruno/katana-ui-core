from __future__ import annotations
import os
import subprocess
import time
from pathlib import Path
from typing import Any
from .matrix_result_summary import matrix_result_summary
from .operate_matrix_check import operate_matrix_check
from .parse_modal_summary import modal_window_contract_failures, parse_modal_summary
from .titlebar_fallback import MATRIX_PRESETS
from .window_names import (
    activate_storybook_window,
    click_modal_and_escape,
    click_modal_center,
    input_cmd,
    read_rows,
    wait_for_modal_window,
    wait_for_window,
    window_names,
)


def probe_modal_window_check(
    root: Path,
    binary: Path,
    helper: Path,
    frames: str,
    check: str,
) -> dict[str, Any]:
    proc = subprocess.Popen(
        [str(binary), "--open-modal-window", frames],
        cwd=root,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
    )
    try:
        window_info = wait_for_modal_window(root)
        if not window_info or not window_info.get("modal_bounds"):
            return {
                "page": "modal",
                "check": check,
                "ok": False,
                "reason": "modal_window_not_ready",
                "last": {"window_names": window_names(root)},
            }
        front_window_after_tab = None
        modal_bounds = window_info["modal_bounds"]
        if check == "modal_focus_trap":
            click_modal_center(root, helper, modal_bounds)
            input_cmd(root, helper, "key", "tab")
            time.sleep(0.2)
            names_after_tab = window_names(root)
            front_window_after_tab = names_after_tab[0] if names_after_tab else None
        click_modal_and_escape(root, helper, modal_bounds)
        if check == "modal_escape_after_close_idempotent" and proc.poll() is None:
            time.sleep(0.05)
            if proc.poll() is None:
                input_cmd(root, helper, "key", "escape")
        try:
            stdout, _stderr = proc.communicate(timeout=4)
            exited_after_escape = proc.returncode == 0
        except subprocess.TimeoutExpired:
            proc.kill()
            stdout, _stderr = proc.communicate(timeout=2)
            exited_after_escape = False
        summary = parse_modal_summary(stdout or "")
        failures = modal_window_contract_failures(
            check,
            window_info,
            summary,
            exited_after_escape,
            front_window_after_tab,
        )
        return {
            "page": "modal",
            "check": check,
            "ok": not failures,
            "reason": "separate_modal_window_contract_matched"
            if not failures
            else "; ".join(failures),
            "last": {
                "window_names": window_info.get("names"),
                "front_window_name": window_info.get("front_window_name"),
                "front_window_after_tab": front_window_after_tab,
                "exited_after_escape": exited_after_escape,
                **summary,
            },
        }
    finally:
        if proc.poll() is None:
            proc.terminate()
            try:
                proc.wait(timeout=2)
            except subprocess.TimeoutExpired:
                proc.kill()


def probe_matrix_check(
    root: Path,
    binary: Path,
    helper: Path,
    output_dir: Path,
    frames: str,
    page: str,
    check: str,
) -> dict[str, Any]:
    if page == "modal":
        return probe_modal_window_check(root, binary, helper, frames, check)
    trace_path = output_dir / f"{page}--{check}.jsonl"
    if trace_path.exists():
        trace_path.unlink()
    env = os.environ.copy()
    env["KUC_STORYBOOK_MOUSE_TRACE"] = str(trace_path)
    env["KUC_STORYBOOK_SCALE"] = "1"
    command = [str(binary), "--open-window", frames, page]
    if preset_index := MATRIX_PRESETS.get((page, check)):
        command.extend(["--preset", str(preset_index)])
    proc = subprocess.Popen(
        command,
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
                "check": check,
                "ok": False,
                "reason": "window_or_trace_not_ready",
            }
        activate_storybook_window(root)
        operate_matrix_check(root, helper, page, check, bounds, first)
        time.sleep(0.5)
        return matrix_result_summary(page, check, read_rows(trace_path))
    finally:
        if proc.poll() is None:
            proc.terminate()
            try:
                proc.wait(timeout=2)
            except subprocess.TimeoutExpired:
                proc.kill()
