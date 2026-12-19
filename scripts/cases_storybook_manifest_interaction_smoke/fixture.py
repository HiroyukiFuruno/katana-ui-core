from __future__ import annotations
from pathlib import Path
from .audit_scenarios import audit_scenarios


def write_fixture(
    root: Path,
    status: str,
    page: str = "button",
    declared_operations: tuple[str, ...] = ("pointer", "keyboard", "timed_tick"),
    required_operations: tuple[str, ...] = ("pointer",),
    audit_operations: tuple[str, ...] = ("pointer",),
    gaps: tuple[str, ...] = (),
    timed_tick_action: str = "progress_tick",
    timed_tick_event: str = "progress_changed",
    timed_tick_state: str = "percent=82",
    pointer_action: str = "progress_change",
    pointer_event: str = "progress_changed",
    pointer_state: str = "percent=82",
    include_timed_cycle: bool = True,
    include_indeterminate_motion: bool = True,
    keyboard_operation: str = "keyboard",
    keyboard_action: str = "copy_selection",
    keyboard_event: str = "clipboard_copy",
    keyboard_clipboard_text_len: int = 12,
    zero_distance_action: str = "none",
    zero_distance_event: str = "none",
    zero_distance_body_pixel_diff: int = 0,
    zero_distance_clipboard_text_len: int = 0,
    acceptance_checks: tuple[str, ...] = (),
) -> tuple[Path, Path]:
    manifest = root / "manifest.json"
    audit = root / "audit.json"
    declared_operations_json = ",".join(f'"{operation}"' for operation in declared_operations)
    operations_json = ",".join(f'"{operation}"' for operation in required_operations)
    acceptance_checks_json = ",".join(f'"{check}"' for check in acceptance_checks)
    acceptance_checks_field = (
        ',"acceptance_checks":[' + acceptance_checks_json + "]"
        if acceptance_checks
        else ""
    )
    scenarios_json = ",".join(
        audit_scenarios(
            page,
            audit_operations,
            timed_tick_action,
            timed_tick_event,
            timed_tick_state,
            pointer_action,
            pointer_event,
            pointer_state,
            include_timed_cycle,
            include_indeterminate_motion,
            keyboard_operation,
            keyboard_action,
            keyboard_event,
            keyboard_clipboard_text_len,
            zero_distance_action,
            zero_distance_event,
            zero_distance_body_pixel_diff,
            zero_distance_clipboard_text_len,
        )
    )
    gaps_json = ",".join(f'"{gap}"' for gap in gaps)
    manifest.write_text(
        "{"
        '"operation_kinds":['
        + declared_operations_json
        + "],"
        '"defaults_by_engine":{"clickable":{"required_operations":['
        + operations_json
        + "]}},"
        '"ui":[{"page":"'
        + page
        + '","engine":"clickable","audit_status":"'
        + status
        + '","gaps":['
        + gaps_json
        + "]"
        + acceptance_checks_field
        + "}]}",
        encoding="utf-8",
    )
    audit.write_text(
        '{"scenarios":[' + scenarios_json + "]}",
        encoding="utf-8",
    )
    return manifest, audit
