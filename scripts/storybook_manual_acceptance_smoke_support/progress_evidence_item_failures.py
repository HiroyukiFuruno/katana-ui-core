from __future__ import annotations
from typing import Any, Protocol
from .command_runner import checkbox_pointer_evidence_item_failures, int_value


def progress_evidence_item_failures(
    page: str,
    check: str,
    item: dict[str, Any],
) -> list[str]:
    failures: list[str] = []
    expected_state = {
        "progress_preview_click": "percent=82",
        "progress_timed_tick": "percent=82",
        "progress_timed_cycle": "percent=0",
        "progress_indeterminate_segment_motion": "percent=82",
    }.get(check)
    expected_kind = "pointer" if check == "progress_preview_click" else "timed_tick"
    expected_action = (
        "progress_change" if check == "progress_preview_click" else "progress_tick"
    )
    if item.get("operation_kind") != expected_kind:
        failures.append(
            f"{page}: manual acceptance evidence {check} must include operation_kind {expected_kind}"
        )
    if item.get("action") != expected_action:
        failures.append(
            f"{page}: manual acceptance evidence {check} must include action {expected_action}"
        )
    if item.get("event") != "progress_changed":
        failures.append(
            f"{page}: manual acceptance evidence {check} must include event progress_changed"
        )
    if expected_state is not None and item.get("state") != expected_state:
        failures.append(
            f"{page}: manual acceptance evidence {check} must include state {expected_state}"
        )
    if int_value(item.get("body_pixel_diff")) <= 0:
        failures.append(
            f"{page}: manual acceptance evidence {check} must include positive body_pixel_diff"
        )
    return failures


def evidence_item_contract_failures(
    page: str,
    check: str,
    item: dict[str, Any],
) -> list[str]:
    failures: list[str] = []
    expected_kind = {
        "text_drag_selection": "drag",
        "text_keyboard_copy": "keyboard",
        "text_keyboard_paste": "keyboard",
        "text_zero_distance_drag_no_selection": "drag",
    }.get(check)
    if expected_kind is not None and item.get("operation_kind") != expected_kind:
        failures.append(
            f"{page}: manual acceptance evidence {check} must include operation_kind {expected_kind}"
        )
    if check == "text_drag_selection" and int_value(item.get("body_pixel_diff")) <= 0:
        failures.append(
            f"{page}: manual acceptance evidence {check} must include positive body_pixel_diff"
        )
    if check == "text_drag_selection":
        if item.get("state") != "selection=active":
            failures.append(
                f"{page}: manual acceptance evidence {check} must include state selection=active"
            )
        if item.get("action") != "select_text":
            failures.append(
                f"{page}: manual acceptance evidence {check} must include action select_text"
            )
        if item.get("event") != "text_selection_changed":
            failures.append(
                f"{page}: manual acceptance evidence {check} must include event text_selection_changed"
            )
    if check == "text_keyboard_copy" and int_value(item.get("clipboard_text_len")) <= 0:
        failures.append(
            f"{page}: manual acceptance evidence {check} must include positive clipboard_text_len"
        )
    if check == "text_keyboard_copy":
        if item.get("state") != "clipboard=selected_text":
            failures.append(
                f"{page}: manual acceptance evidence {check} must include state clipboard=selected_text"
            )
        if item.get("action") != "copy_selection":
            failures.append(
                f"{page}: manual acceptance evidence {check} must include action copy_selection"
            )
        if item.get("event") != "clipboard_copy":
            failures.append(
                f"{page}: manual acceptance evidence {check} must include event clipboard_copy"
            )
    if check == "text_zero_distance_drag_no_selection":
        if item.get("state") != "idle":
            failures.append(
                f"{page}: manual acceptance evidence {check} must include state idle"
            )
        if int_value(item.get("body_pixel_diff")) != 0:
            failures.append(
                f"{page}: manual acceptance evidence {check} must include zero body_pixel_diff"
            )
        if int_value(item.get("clipboard_text_len")) != 0:
            failures.append(
                f"{page}: manual acceptance evidence {check} must include zero clipboard_text_len"
            )
        if item.get("action") != "none":
            failures.append(
                f"{page}: manual acceptance evidence {check} must include action none"
            )
        if item.get("event") != "none":
            failures.append(
                f"{page}: manual acceptance evidence {check} must include event none"
            )
    if check == "text_keyboard_paste":
        if item.get("state") != "idle":
            failures.append(
                f"{page}: manual acceptance evidence {check} must include state idle"
            )
        if int_value(item.get("body_pixel_diff")) != 0:
            failures.append(
                f"{page}: manual acceptance evidence {check} must not change rendered text pixels"
            )
        if int_value(item.get("clipboard_text_len")) != 0:
            failures.append(
                f"{page}: manual acceptance evidence {check} must not copy text to clipboard"
            )
        if item.get("action") != "none":
            failures.append(
                f"{page}: manual acceptance evidence {check} must include action none"
            )
        if item.get("event") != "none":
            failures.append(
                f"{page}: manual acceptance evidence {check} must include event none"
            )
    if check in ("row_click", "checkbox_pointer_checks_both_rows"):
        failures.extend(checkbox_pointer_evidence_item_failures(page, check, item))
    if check.startswith("progress_"):
        failures.extend(progress_evidence_item_failures(page, check, item))
    return failures
