from __future__ import annotations
from pathlib import Path


def write_manifest(path: Path, body: str) -> None:
    path.write_text("{" + body + "}", encoding="utf-8")


def evidence_item_for(page: str, check: str) -> dict[str, object]:
    item: dict[str, object] = {
        "check": check,
        "passed": True,
    }
    if page == "text" and check == "text_drag_selection":
        item["operation_kind"] = "drag"
        item["state"] = "selection=active"
        item["action"] = "select_text"
        item["event"] = "text_selection_changed"
        item["body_pixel_diff"] = 12
    if page == "text" and check == "text_keyboard_copy":
        item["operation_kind"] = "keyboard"
        item["state"] = "clipboard=selected_text"
        item["action"] = "copy_selection"
        item["event"] = "clipboard_copy"
        item["clipboard_text_len"] = 8
    if page == "text" and check == "text_keyboard_paste":
        item["operation_kind"] = "keyboard"
        item["state"] = "idle"
        item["action"] = "none"
        item["event"] = "none"
    if page == "text" and check == "text_zero_distance_drag_no_selection":
        item["operation_kind"] = "drag"
        item["state"] = "idle"
        item["body_pixel_diff"] = 0
        item["clipboard_text_len"] = 0
        item["action"] = "none"
        item["event"] = "none"
    if page == "checkbox" and check in ("row_click", "checkbox_pointer_checks_both_rows"):
        item["operation_kind"] = "pointer"
        item["action"] = "checkbox_toggle"
        item["event"] = "checked_changed"
        item["body_pixel_diff"] = 18
    if page == "progress-bar":
        item["operation_kind"] = (
            "pointer" if check == "progress_preview_click" else "timed_tick"
        )
        item["state"] = {
            "progress_preview_click": "percent=82",
            "progress_timed_tick": "percent=82",
            "progress_timed_cycle": "percent=0",
            "progress_indeterminate_segment_motion": "percent=82",
        }.get(check, "percent=82")
        item["action"] = (
            "progress_change"
            if check == "progress_preview_click"
            else "progress_tick"
        )
        item["event"] = "progress_changed"
        item["body_pixel_diff"] = 20
    return item


def evidence_contract_for(page: str) -> list[dict[str, str]]:
    if page != "text":
        return []
    return [
        {
            "check": "text_drag_selection",
            "operation_kind": "drag",
            "state": "selection=active",
            "action": "select_text",
            "event": "text_selection_changed",
        },
        {
            "check": "text_keyboard_copy",
            "operation_kind": "keyboard",
            "state": "clipboard=selected_text",
            "action": "copy_selection",
            "event": "clipboard_copy",
        },
        {
            "check": "text_keyboard_paste",
            "operation_kind": "keyboard",
            "state": "idle",
            "action": "none",
            "event": "none",
        },
        {
            "check": "text_zero_distance_drag_no_selection",
            "operation_kind": "drag",
            "state": "idle",
            "action": "none",
            "event": "none",
        },
    ]


def command_for(page: str) -> str:
    return (
        "rtk cargo run --release -p katana-ui-core-storybook --bin "
        f"katana-ui-core-storybook --locked -- --open-window {page}"
    )


def manual_acceptance_order_for(page: str) -> int:
    return {
        "text": 10,
        "checkbox": 20,
        "progress-bar": 30,
        "tooltip": 40,
        "modal": 50,
        "tree-view": 60,
    }.get(page, 999)


def depends_on_for(page: str) -> list[str]:
    return {
        "text": [],
        "checkbox": ["text"],
        "progress-bar": ["text"],
        "tooltip": ["text", "checkbox"],
        "modal": ["text", "checkbox", "tooltip"],
        "tree-view": ["text", "checkbox"],
    }.get(page, [])


def dependency_layer_for(page: str) -> str:
    return {
        "text": "foundation-text-selection",
        "checkbox": "binary-choice-state-display",
        "progress-bar": "feedback-motion-meter",
        "tooltip": "overlay-anchor-hover-focus",
        "modal": "overlay-modal-focus-dismiss",
        "tree-view": "selection-tree-scroll-context",
    }.get(page, "")


def required_operations_for(page: str) -> list[str]:
    return {
        "text": ["pointer", "drag", "keyboard"],
        "checkbox": ["pointer", "keyboard", "focus", "hover"],
        "progress-bar": ["pointer", "timed_tick"],
        "tooltip": ["pointer", "hover", "focus"],
        "modal": ["pointer", "keyboard", "focus"],
        "tree-view": ["pointer", "keyboard", "focus", "hover", "scroll", "context_menu"],
    }.get(page, [])
