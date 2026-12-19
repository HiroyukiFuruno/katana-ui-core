from __future__ import annotations
from typing import Any
from .interaction_contracts import EXPECTED_MATRIX_CONTRACTS, NO_STATE_MATRIX_SCENARIOS
from .operate_required_operation import state_rows
from .titlebar_fallback import EXPECTED_TRACE_CONTRACTS


def trace_matches(row: dict[str, Any], expected: dict[str, object]) -> bool:
    for key, value in expected.items():
        if key.endswith("__min"):
            actual = row.get(key.removesuffix("__min"))
            if not isinstance(actual, (int, float)) or not isinstance(value, (int, float)):
                return False
            if actual < value:
                return False
            continue
        actual = row.get(key)
        if isinstance(value, bool):
            if actual is not value:
                return False
            continue
        if isinstance(value, int):
            if actual != value:
                return False
            continue
        if str(actual) != str(value):
            return False
    return True


def trace_contract_failures(page: str, rows: list[dict[str, Any]]) -> list[str]:
    contracts = EXPECTED_TRACE_CONTRACTS.get(page, [])
    failures: list[str] = []
    for expected in contracts:
        if not any(trace_matches(row, expected) for row in rows):
            expected_label = ", ".join(f"{key}={value}" for key, value in expected.items())
            failures.append(f"missing trace contract: {expected_label}")
    return failures


def matrix_contract_failures(page: str, check: str, rows: list[dict[str, Any]]) -> list[str]:
    if (page, check) in NO_STATE_MATRIX_SCENARIOS:
        changed = state_rows(rows)
        if changed:
            last = changed[-1]
            return [
                "expected no state change, got "
                f"{last.get('last_action')}/{last.get('last_event')}/{last.get('state_label')}"
            ]
        return []
    if (page, check) == ("progress-bar", "progress_indeterminate_segment_motion"):
        segment_positions = [
            row.get("progress_segment_x")
            for row in rows
            if isinstance(row.get("progress_segment_x"), int)
        ]
        if len(set(segment_positions)) < 2:
            return ["expected indeterminate progress segment x to move across frames"]
    contracts = EXPECTED_MATRIX_CONTRACTS.get((page, check), [])
    if not contracts:
        return [f"missing matrix expectation for {page}:{check}"]
    failures: list[str] = []
    for expected in contracts:
        if not any(trace_matches(row, expected) for row in rows):
            expected_label = ", ".join(f"{key}={value}" for key, value in expected.items())
            failures.append(f"missing trace contract: {expected_label}")
    return failures


def result_summary(page: str, rows: list[dict[str, Any]]) -> dict[str, Any]:
    changed_rows = state_rows(rows)
    last = rows[-1] if rows else {}
    contract_failures = trace_contract_failures(page, rows)
    if page in EXPECTED_TRACE_CONTRACTS:
        ok = not contract_failures
        reason = "trace_contract_matched" if ok else "; ".join(contract_failures)
    else:
        ok = bool(changed_rows)
        reason = "state_changed" if changed_rows else "no_state_change"
    return {
        "page": page,
        "ok": ok,
        "reason": reason,
        "last": {
            key: last.get(key)
            for key in [
                "frame",
                "action_count",
                "settings_revision",
                "last_action",
                "last_event",
                "state_label",
                "last_setting",
                "last_setting_value",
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
            for row in changed_rows[-3:]
        ],
    }
