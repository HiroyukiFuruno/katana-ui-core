from __future__ import annotations
from typing import Any
from .parse_args import (
    acceptance_check_name,
    has_progress_bar_indeterminate_motion_contract,
    has_progress_bar_pointer_contract,
    has_progress_bar_timed_cycle_contract,
    has_progress_bar_timed_tick_contract,
    has_text_entry_paste_contract,
    has_text_keyboard_copy_contract,
    has_text_keyboard_paste_ignored_contract,
    has_text_zero_distance_drag_contract,
)


def operation_kinds(manifest: dict[str, Any]) -> set[str]:
    values = manifest.get("operation_kinds", [])
    if not isinstance(values, list):
        return set()
    return {value for value in values if isinstance(value, str)}


def string_values(values: Any) -> list[str]:
    if not isinstance(values, list):
        return []
    return [value for value in values if isinstance(value, str)]


def has_manual_acceptance_pending(gaps: Any) -> bool:
    if not isinstance(gaps, list):
        return False
    return any(
        isinstance(gap, str) and "manual_acceptance_pending" in gap for gap in gaps
    )


def defaults_for(entry: dict[str, Any], manifest: dict[str, Any]) -> dict[str, Any]:
    engine = entry.get("engine")
    defaults = manifest.get("defaults_by_engine", {})
    if not isinstance(engine, str) or not isinstance(defaults, dict):
        return {}
    value = defaults.get(engine)
    if isinstance(value, dict):
        return value
    return {}


def entry_failures(
    entry: dict[str, Any],
    manifest: dict[str, Any],
    scenarios: dict[str, list[dict[str, Any]]],
) -> list[str]:
    page = entry.get("page", "<missing>")
    status = entry.get("audit_status")
    failures: list[str] = []
    gaps = entry.get("gaps", [])
    manual_pending = has_manual_acceptance_pending(gaps)
    if status != "verified" and not manual_pending:
        failures.append(f"{page}: audit_status must be verified before interaction smoke passes")
    defaults = defaults_for(entry, manifest)
    operations = entry.get("required_operations", defaults.get("required_operations", []))
    if not operations:
        failures.append(f"{page}: required_operations is empty")
    declared_operations = operation_kinds(manifest)
    undeclared_operations = sorted(
        operation
        for operation in operations
        if isinstance(operation, str)
        and declared_operations
        and operation not in declared_operations
    )
    for operation in undeclared_operations:
        failures.append(
            f"{page}: required operation is not declared in operation_kinds: {operation}"
        )
    page_scenarios = scenarios.get(page)
    if not page_scenarios:
        failures.append(f"{page}: live interaction audit scenario is missing")
        return failures
    if not any(scenario.get("passed") is True for scenario in page_scenarios):
        failures.append(f"{page}: live interaction audit did not pass")
    if not any(scenario.get("body_pixel_diff", 0) > 0 for scenario in page_scenarios):
        failures.append(f"{page}: live interaction audit did not repaint component body")
    covered_operations = {
        scenario.get("operation_kind")
        for scenario in page_scenarios
        if scenario.get("passed") is True
    }
    missing_operations = sorted(
        operation
        for operation in operations
        if isinstance(operation, str) and operation not in covered_operations
    )
    if missing_operations:
        failures.append(
            f"{page}: live interaction audit missing required operation(s): "
            + ", ".join(missing_operations)
        )
    acceptance_checks = string_values(entry.get("acceptance_checks", []))
    if acceptance_checks:
        covered_checks = {
            acceptance_check_name(entry, scenario)
            for scenario in page_scenarios
            if scenario.get("passed") is True
        }
        missing_checks = sorted(
            check for check in acceptance_checks if check not in covered_checks
        )
        if missing_checks:
            failures.append(
                f"{page}: live interaction audit missing acceptance check(s): "
                + ", ".join(missing_checks)
            )
    if page == "progress-bar" and not has_progress_bar_timed_tick_contract(page_scenarios):
        failures.append(
            "progress-bar: timed_tick must pass progress_tick/progress_changed with percent=82 and repaint"
        )
    if page == "progress-bar" and not has_progress_bar_pointer_contract(page_scenarios):
        failures.append(
            "progress-bar: pointer preview click must pass progress_change/progress_changed with percent=82 and repaint"
        )
    if page == "progress-bar" and not has_progress_bar_timed_cycle_contract(page_scenarios):
        failures.append(
            "progress-bar: timed_tick must include progress_timed_cycle to percent=0 with repaint"
        )
    if page == "progress-bar" and not has_progress_bar_indeterminate_motion_contract(
        page_scenarios
    ):
        failures.append(
            "progress-bar: timed_tick must include indeterminate segment motion with repaint"
        )
    if page == "text" and not has_text_keyboard_copy_contract(page_scenarios):
        failures.append(
            "text: keyboard copy must produce clipboard payload through copy_selection/clipboard_copy"
        )
    if page == "text" and not has_text_keyboard_paste_ignored_contract(page_scenarios):
        failures.append("text: keyboard paste must be ignored for display Text")
    if page == "text-input" and not has_text_entry_paste_contract(
        page_scenarios, "text_input_paste"
    ):
        failures.append(
            "text-input: keyboard paste must replace selection through text_input_paste/clipboard_paste"
        )
    if page == "text-area" and not has_text_entry_paste_contract(
        page_scenarios, "text_area_paste"
    ):
        failures.append(
            "text-area: keyboard paste must replace selection through text_area_paste/clipboard_paste"
        )
    if page == "text" and not has_text_zero_distance_drag_contract(page_scenarios):
        failures.append(
            "text: zero-distance drag must not select, repaint selection, or copy payload"
        )
    return failures
