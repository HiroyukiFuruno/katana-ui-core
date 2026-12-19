from __future__ import annotations
import json
from pathlib import Path
from typing import Any
from .operate_required_operation import state_rows
from .trace_matches import matrix_contract_failures


def matrix_result_summary(page: str, check: str, rows: list[dict[str, Any]]) -> dict[str, Any]:
    last = rows[-1] if rows else {}
    failures = matrix_contract_failures(page, check, rows)
    ok = not failures
    return {
        "page": page,
        "check": check,
        "ok": ok,
        "reason": "trace_contract_matched" if ok else "; ".join(failures),
        "last": {
            key: last.get(key)
            for key in [
                "frame",
                "action_count",
                "settings_revision",
                "last_action",
                "last_event",
                "state_label",
                "text_selection_active",
                "clipboard_text_len",
                "progress_percent",
                "progress_segment_x",
                "progress_segment_width",
                "checkbox_0_checked",
                "checkbox_1_checked",
                "checkbox_focused_index",
                "checkbox_hovered_index",
            ]
        },
        "state_tail": [
            {
                key: row.get(key)
                for key in [
                    "frame",
                    "action_count",
                    "settings_revision",
                    "last_action",
                    "last_event",
                    "state_label",
                    "text_selection_active",
                    "clipboard_text_len",
                    "progress_percent",
                    "progress_segment_x",
                    "progress_segment_width",
                    "checkbox_0_checked",
                    "checkbox_1_checked",
                    "checkbox_focused_index",
                    "checkbox_hovered_index",
                ]
            }
            for row in state_rows(rows)[-3:]
        ],
    }


def passed_audit_scenarios_by_operation(
    audit_path: Path,
) -> dict[tuple[str, str], list[dict[str, Any]]]:
    data = json.loads(audit_path.read_text())
    scenarios = data.get("scenarios", [])
    if not isinstance(scenarios, list):
        raise SystemExit("audit `scenarios` must be an array")
    by_operation: dict[tuple[str, str], list[dict[str, Any]]] = {}
    for scenario in scenarios:
        if not isinstance(scenario, dict) or not scenario.get("passed"):
            continue
        page = scenario.get("page")
        operation_kind = scenario.get("operation_kind")
        if not isinstance(page, str) or not isinstance(operation_kind, str):
            continue
        by_operation.setdefault((page, operation_kind), []).append(scenario)
    return by_operation


def state_label_matches(actual: object, expected: str) -> bool:
    actual_value = str(actual)
    if actual_value == expected:
        return True
    expected_tokens = expected.split()
    if not expected_tokens:
        return False
    actual_tokens = set(actual_value.split())
    return all(token in actual_tokens for token in expected_tokens)


def trace_matches_audit_scenario(row: dict[str, Any], scenario: dict[str, Any]) -> bool:
    action = str(scenario.get("action", "none"))
    event = str(scenario.get("event", "none"))
    state = str(scenario.get("state", "idle"))
    if action == "none" and event == "none":
        return (
            row.get("action_count", 0) == 0
            and row.get("last_action") == "none"
            and row.get("last_event") == "none"
        )
    if row.get("last_action") != action:
        return False
    if row.get("last_event") != event:
        if row.get("state_label") == state and action.endswith("context_pin"):
            return True
        return False
    if state != "idle" and not state_label_matches(row.get("state_label"), state):
        return False
    return True


def visual_only_audit_scenarios(scenarios: list[dict[str, Any]]) -> bool:
    return bool(scenarios) and all(
        scenario.get("action") == "none" and scenario.get("event") == "none"
        for scenario in scenarios
    )


def full_sweep_contract_failures(
    page: str,
    operation: str,
    rows_after_operation: list[dict[str, Any]],
    scenarios: list[dict[str, Any]],
) -> list[str]:
    if not scenarios:
        return [f"missing passed headless audit scenario for {page}:{operation}"]
    if visual_only_audit_scenarios(scenarios):
        changed = state_rows(rows_after_operation)
        if changed:
            last = changed[-1]
            return [
                "expected visual-only native operation without Storybook action, got "
                f"{last.get('last_action')}/{last.get('last_event')}/{last.get('state_label')}"
            ]
        return []
    if any(
        trace_matches_audit_scenario(row, scenario)
        for row in rows_after_operation
        for scenario in scenarios
    ):
        return []
    expected = [
        f"{scenario.get('operation')}:{scenario.get('action')}/"
        f"{scenario.get('event')}/{scenario.get('state')}"
        for scenario in scenarios[:4]
    ]
    return [f"native trace did not match passed audit scenario: expected one of {expected}"]
