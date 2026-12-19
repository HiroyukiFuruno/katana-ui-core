from __future__ import annotations



def preview_click_scenario(state: str, body_pixel_diff: int) -> dict[str, object]:
    return {
        "page": "progress-bar",
        "operation": "preview_click",
        "operation_kind": "pointer",
        "passed": True,
        "state": state,
        "action": "progress_change",
        "event": "progress_changed",
        "body_pixel_diff": body_pixel_diff,
    }


def text_scenario(
    operation: str,
    body_pixel_diff: int,
    clipboard_text_len: int,
) -> dict[str, object]:
    action = "none"
    event = "none"
    state = "idle"
    if operation == "text_drag_selection":
        state = "selection=active"
        action = "select_text"
        event = "text_selection_changed"
    if operation == "text_keyboard_copy":
        state = "clipboard=selected_text"
        action = "copy_selection"
        event = "clipboard_copy"
    operation_kind = (
        "keyboard"
        if operation in ("text_keyboard_copy", "text_keyboard_paste")
        else "drag"
    )
    return {
        "page": "text",
        "operation": operation,
        "operation_kind": operation_kind,
        "passed": True,
        "state": state,
        "action": action,
        "event": event,
        "body_pixel_diff": body_pixel_diff,
        "clipboard_text_len": clipboard_text_len,
    }
