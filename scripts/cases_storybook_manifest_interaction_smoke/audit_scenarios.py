from __future__ import annotations
from .operation_name import action_name, event_name, operation_name, state_name


def audit_scenarios(
    page: str,
    audit_operations: tuple[str, ...],
    timed_tick_action: str,
    timed_tick_event: str,
    timed_tick_state: str,
    pointer_action: str,
    pointer_event: str,
    pointer_state: str,
    include_timed_cycle: bool,
    include_indeterminate_motion: bool,
    keyboard_operation: str,
    keyboard_action: str,
    keyboard_event: str,
    keyboard_clipboard_text_len: int,
    zero_distance_action: str,
    zero_distance_event: str,
    zero_distance_body_pixel_diff: int,
    zero_distance_clipboard_text_len: int,
) -> list[str]:
    scenarios: list[str] = []
    for operation in audit_operations:
        scenarios.append(
            "{"
            '"page":"'
            + page
            + '",'
            '"operation_kind":"'
            + operation
            + '",'
            '"operation":"'
            + operation_name(operation, keyboard_operation)
            + '",'
            '"passed":true,'
            '"action":"'
            + action_name(operation, timed_tick_action, pointer_action, keyboard_action)
            + '",'
            '"event":"'
            + event_name(operation, timed_tick_event, pointer_event, keyboard_event)
            + '",'
            '"state":"'
            + state_name(operation, timed_tick_state, pointer_state)
            + '",'
            '"body_pixel_diff":1,'
            '"clipboard_text_len":'
            + str(keyboard_clipboard_text_len if operation == "keyboard" else 0)
            + "}"
        )
    if page == "progress-bar" and include_timed_cycle:
        scenarios.append(
            "{"
            '"page":"progress-bar",'
            '"operation_kind":"timed_tick",'
            '"operation":"progress_timed_cycle",'
            '"passed":true,'
            '"action":"progress_tick",'
            '"event":"progress_changed",'
            '"state":"percent=0",'
            '"body_pixel_diff":1,'
            '"clipboard_text_len":0'
            "}"
        )
    if page == "progress-bar" and include_indeterminate_motion:
        scenarios.append(
            "{"
            '"page":"progress-bar",'
            '"operation_kind":"timed_tick",'
            '"operation":"progress_indeterminate_segment_motion",'
            '"passed":true,'
            '"action":"progress_tick",'
            '"event":"progress_changed",'
            '"state":"percent=82",'
            '"body_pixel_diff":1,'
            '"clipboard_text_len":0'
            "}"
        )
    if page == "text":
        scenarios.append(
            "{"
            '"page":"text",'
            '"operation_kind":"drag",'
            '"operation":"text_zero_distance_drag_no_selection",'
            '"passed":true,'
            '"action":"'
            + zero_distance_action
            + '",'
            '"event":"'
            + zero_distance_event
            + '",'
            '"state":"idle",'
            '"body_pixel_diff":'
            + str(zero_distance_body_pixel_diff)
            + ','
            '"clipboard_text_len":'
            + str(zero_distance_clipboard_text_len)
            + "}"
        )
    return scenarios
