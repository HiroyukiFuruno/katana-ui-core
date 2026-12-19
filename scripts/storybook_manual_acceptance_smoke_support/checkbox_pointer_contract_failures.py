from __future__ import annotations
from typing import Any, Protocol
from .command_runner import audit_operation_for_check, int_value


def checkbox_pointer_contract_failures(
    page: str,
    check: str,
    scenario: dict[str, Any],
) -> list[str]:
    failures: list[str] = []
    if scenario.get("operation_kind") != "pointer":
        failures.append(f"{page}: {check} must be a pointer operation")
    if scenario.get("action") != "checkbox_toggle":
        failures.append(f"{page}: {check} must use action checkbox_toggle")
    if scenario.get("event") != "checked_changed":
        failures.append(f"{page}: {check} must emit event checked_changed")
    if int_value(scenario.get("body_pixel_diff")) <= 0:
        failures.append(f"{page}: {check} must change rendered checkbox pixels")
    return failures


def text_contract_failures(
    page: str,
    check: str,
    scenario: dict[str, Any],
) -> list[str]:
    failures: list[str] = []
    if check == "text_drag_selection" and int_value(scenario.get("body_pixel_diff")) <= 0:
        failures.append(f"{page}: {check} must change rendered selection pixels")
    if check == "text_drag_selection":
        if scenario.get("state") != "selection=active":
            failures.append(f"{page}: {check} must reach state selection=active")
        if scenario.get("action") != "select_text":
            failures.append(f"{page}: {check} must emit action select_text")
        if scenario.get("event") != "text_selection_changed":
            failures.append(f"{page}: {check} must emit event text_selection_changed")
    if check == "text_keyboard_copy" and int_value(scenario.get("clipboard_text_len")) <= 0:
        failures.append(f"{page}: {check} must copy selectable text to clipboard")
    if check == "text_keyboard_copy":
        if scenario.get("state") != "clipboard=selected_text":
            failures.append(f"{page}: {check} must reach state clipboard=selected_text")
        if scenario.get("action") != "copy_selection":
            failures.append(f"{page}: {check} must emit action copy_selection")
        if scenario.get("event") != "clipboard_copy":
            failures.append(f"{page}: {check} must emit event clipboard_copy")
    if check == "text_zero_distance_drag_no_selection":
        if scenario.get("state") != "idle":
            failures.append(f"{page}: {check} must remain state idle")
        if int_value(scenario.get("body_pixel_diff")) != 0:
            failures.append(f"{page}: {check} must not change rendered selection pixels")
        if int_value(scenario.get("clipboard_text_len")) != 0:
            failures.append(f"{page}: {check} must not copy text to clipboard")
        if scenario.get("action") != "none":
            failures.append(f"{page}: {check} must not emit a selection action")
        if scenario.get("event") != "none":
            failures.append(f"{page}: {check} must not emit a selection event")
    if check == "text_keyboard_paste":
        if scenario.get("state") != "idle":
            failures.append(f"{page}: {check} must remain state idle")
        if int_value(scenario.get("body_pixel_diff")) != 0:
            failures.append(f"{page}: {check} must not change rendered text pixels")
        if int_value(scenario.get("clipboard_text_len")) != 0:
            failures.append(f"{page}: {check} must not copy text to clipboard")
        if scenario.get("action") != "none":
            failures.append(f"{page}: {check} must not emit a paste action")
        if scenario.get("event") != "none":
            failures.append(f"{page}: {check} must not emit a paste event")
    expected_kind = {
        "text_drag_selection": "drag",
        "text_keyboard_copy": "keyboard",
        "text_keyboard_paste": "keyboard",
        "text_zero_distance_drag_no_selection": "drag",
    }.get(check)
    if expected_kind is not None and scenario.get("operation_kind") != expected_kind:
        failures.append(f"{page}: {check} must be a {expected_kind} operation")
    return failures


def progress_contract_failures(
    page: str,
    check: str,
    scenario: dict[str, Any],
) -> list[str]:
    failures: list[str] = []
    expected_state = {
        "progress_preview_click": "percent=82",
        "progress_timed_tick": "percent=82",
        "progress_timed_cycle": "percent=0",
        "progress_indeterminate_segment_motion": "percent=82",
    }.get(check)
    expected_kind = "pointer" if check == "progress_preview_click" else "timed_tick"
    expected_action = "progress_change" if check == "progress_preview_click" else "progress_tick"
    if scenario.get("operation_kind") != expected_kind:
        failures.append(f"{page}: {check} must be a {expected_kind} operation")
    if scenario.get("action") != expected_action:
        failures.append(f"{page}: {check} must use action {expected_action}")
    if scenario.get("event") != "progress_changed":
        failures.append(f"{page}: {check} must emit event progress_changed")
    if expected_state is not None and scenario.get("state") != expected_state:
        failures.append(f"{page}: {check} must reach state {expected_state}")
    if int_value(scenario.get("body_pixel_diff")) <= 0:
        failures.append(f"{page}: {check} must change rendered progress pixels")
    return failures


def scenario_contract_failures(
    page: str,
    check: str,
    scenario: dict[str, Any],
) -> list[str]:
    failures: list[str] = []
    if scenario.get("passed") is not True:
        failures.append(f"{page}: {check} must pass live interaction audit")
    if check.startswith("progress_"):
        failures.extend(progress_contract_failures(page, check, scenario))
    if check in ("row_click", "checkbox_pointer_checks_both_rows"):
        failures.extend(checkbox_pointer_contract_failures(page, check, scenario))
    if check.startswith("text_"):
        failures.extend(text_contract_failures(page, check, scenario))
    return failures


def acceptance_audit_failures(
    entry: dict[str, Any],
    audit: dict[tuple[str, str], dict[str, Any]],
) -> list[str]:
    page = entry.get("page")
    if not isinstance(page, str):
        return []
    failures: list[str] = []
    checks = entry.get("acceptance_checks", [])
    if not isinstance(checks, list):
        return [f"{page}: acceptance_checks must be a list"]
    for check in checks:
        if not isinstance(check, str):
            continue
        scenario = audit.get((page, audit_operation_for_check(check)))
        if scenario is None:
            failures.append(f"{page}: {check} is missing from live interaction audit")
            continue
        failures.extend(scenario_contract_failures(page, check, scenario))
    return failures


def string_values(values: Any) -> list[str]:
    if not isinstance(values, list):
        return []
    return [value for value in values if isinstance(value, str)]
