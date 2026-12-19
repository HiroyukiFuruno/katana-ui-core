from __future__ import annotations



def operation_name(operation: str, keyboard_operation: str) -> str:
    if operation == "timed_tick":
        return "progress_timed_tick"
    if operation == "pointer":
        return "preview_click"
    if operation == "keyboard":
        return keyboard_operation
    if operation == "drag":
        return "text_drag_selection"
    return operation


def action_name(
    operation: str,
    timed_tick_action: str,
    pointer_action: str,
    keyboard_action: str,
) -> str:
    if operation == "timed_tick":
        return timed_tick_action
    if operation == "pointer":
        return pointer_action
    if operation == "keyboard":
        return keyboard_action
    return operation


def event_name(
    operation: str,
    timed_tick_event: str,
    pointer_event: str,
    keyboard_event: str,
) -> str:
    if operation == "timed_tick":
        return timed_tick_event
    if operation == "pointer":
        return pointer_event
    if operation == "keyboard":
        return keyboard_event
    return operation


def state_name(operation: str, timed_tick_state: str, pointer_state: str) -> str:
    if operation == "timed_tick":
        return timed_tick_state
    if operation == "pointer":
        return pointer_state
    return operation
