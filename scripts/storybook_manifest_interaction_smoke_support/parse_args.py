from __future__ import annotations
import argparse
from pathlib import Path
from typing import Any
from .context import AUDIT_PATH, MANIFEST_PATH


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[2])
    parser.add_argument("--manifest", type=Path, default=MANIFEST_PATH)
    parser.add_argument("--audit", type=Path, default=AUDIT_PATH)
    return parser.parse_args()


def has_progress_bar_timed_tick_contract(
    page_scenarios: list[dict[str, Any]],
) -> bool:
    for scenario in page_scenarios:
        state = scenario.get("state")
        if (
            scenario.get("operation") == "progress_timed_tick"
            and scenario.get("operation_kind") == "timed_tick"
            and scenario.get("passed") is True
            and scenario.get("action") == "progress_tick"
            and scenario.get("event") == "progress_changed"
            and state == "percent=82"
            and scenario.get("body_pixel_diff", 0) > 0
        ):
            return True
    return False


def has_progress_bar_pointer_contract(page_scenarios: list[dict[str, Any]]) -> bool:
    for scenario in page_scenarios:
        if (
            scenario.get("operation") == "preview_click"
            and scenario.get("operation_kind") == "pointer"
            and scenario.get("passed") is True
            and scenario.get("action") == "progress_change"
            and scenario.get("event") == "progress_changed"
            and scenario.get("state") == "percent=82"
            and scenario.get("body_pixel_diff", 0) > 0
        ):
            return True
    return False


def acceptance_check_name(entry: dict[str, Any], scenario: dict[str, Any]) -> Any:
    if entry.get("page") == "progress-bar" and scenario.get("operation") == "preview_click":
        return "progress_preview_click"
    return scenario.get("operation")


def has_progress_bar_timed_cycle_contract(
    page_scenarios: list[dict[str, Any]],
) -> bool:
    for scenario in page_scenarios:
        if (
            scenario.get("operation") == "progress_timed_cycle"
            and scenario.get("operation_kind") == "timed_tick"
            and scenario.get("passed") is True
            and scenario.get("action") == "progress_tick"
            and scenario.get("event") == "progress_changed"
            and scenario.get("state") == "percent=0"
            and scenario.get("body_pixel_diff", 0) > 0
        ):
            return True
    return False


def has_progress_bar_indeterminate_motion_contract(
    page_scenarios: list[dict[str, Any]],
) -> bool:
    for scenario in page_scenarios:
        if (
            scenario.get("operation") == "progress_indeterminate_segment_motion"
            and scenario.get("operation_kind") == "timed_tick"
            and scenario.get("passed") is True
            and scenario.get("action") == "progress_tick"
            and scenario.get("event") == "progress_changed"
            and scenario.get("state") == "percent=82"
            and scenario.get("body_pixel_diff", 0) > 0
        ):
            return True
    return False


def has_text_keyboard_copy_contract(page_scenarios: list[dict[str, Any]]) -> bool:
    for scenario in page_scenarios:
        if (
            scenario.get("operation") == "text_keyboard_copy"
            and scenario.get("operation_kind") == "keyboard"
            and scenario.get("passed") is True
            and scenario.get("action") == "copy_selection"
            and scenario.get("event") == "clipboard_copy"
            and scenario.get("clipboard_text_len", 0) > 0
        ):
            return True
    return False


def has_text_keyboard_paste_ignored_contract(
    page_scenarios: list[dict[str, Any]],
) -> bool:
    for scenario in page_scenarios:
        if (
            scenario.get("operation") == "text_keyboard_paste"
            and scenario.get("operation_kind") == "keyboard"
            and scenario.get("passed") is True
            and scenario.get("action") == "none"
            and scenario.get("event") == "none"
        ):
            return True
    return False


def has_text_entry_paste_contract(
    page_scenarios: list[dict[str, Any]], expected_action: str
) -> bool:
    for scenario in page_scenarios:
        if (
            scenario.get("operation") == "text_keyboard_paste"
            and scenario.get("operation_kind") == "keyboard"
            and scenario.get("passed") is True
            and scenario.get("action") == expected_action
            and scenario.get("event") == "clipboard_paste"
            and scenario.get("state") == "value=pasted"
        ):
            return True
    return False


def has_text_zero_distance_drag_contract(page_scenarios: list[dict[str, Any]]) -> bool:
    for scenario in page_scenarios:
        if (
            scenario.get("operation") == "text_zero_distance_drag_no_selection"
            and scenario.get("operation_kind") == "drag"
            and scenario.get("passed") is True
            and scenario.get("action") == "none"
            and scenario.get("event") == "none"
            and scenario.get("body_pixel_diff", -1) == 0
            and scenario.get("clipboard_text_len", -1) == 0
        ):
            return True
    return False
