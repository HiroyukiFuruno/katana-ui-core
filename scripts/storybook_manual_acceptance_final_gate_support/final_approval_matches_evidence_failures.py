from __future__ import annotations
from typing import Any
from storybook_manual_acceptance_queue import MANIFEST_PATH, MANUAL_GATE, manual_acceptance_queue
from .parse_args import string_values
from .progress_final_evidence_failures import final_evidence_item_contract_failures


def final_approval_matches_evidence_failures(
    page: str,
    approval: dict[str, Any],
    evidence_entry: dict[str, Any],
    expected_checks: list[str],
    expected_observations: list[str],
    expected_frames: int | None = None,
    expected_command: str | None = None,
    expected_smoke_command: str | None = None,
    expected_evidence_contract: list[dict[str, str]] | None = None,
) -> list[str]:
    failures: list[str] = []
    for key in ("command", "smoke_command", "minimum_observation_frames"):
        if approval.get(key) != evidence_entry.get(key):
            failures.append(f"{page}: final approval {key} does not match evidence")
    if expected_command is not None:
        if approval.get("command") != expected_command:
            failures.append(f"{page}: final approval command must match manifest")
        if evidence_entry.get("command") != expected_command:
            failures.append(f"{page}: final evidence command must match manifest")
    if expected_smoke_command is not None:
        if approval.get("smoke_command") != expected_smoke_command:
            failures.append(f"{page}: final approval smoke_command must match manifest")
        if evidence_entry.get("smoke_command") != expected_smoke_command:
            failures.append(f"{page}: final evidence smoke_command must match manifest")
    if expected_frames is not None:
        if approval.get("minimum_observation_frames") != expected_frames:
            failures.append(
                f"{page}: final approval minimum_observation_frames must match manifest"
            )
        if evidence_entry.get("minimum_observation_frames") != expected_frames:
            failures.append(
                f"{page}: final evidence minimum_observation_frames must match manifest"
            )
    approval_observations = string_values(approval.get("acceptance_observations", []))
    evidence_observations = string_values(evidence_entry.get("acceptance_observations", []))
    if approval_observations != expected_observations:
        failures.append(f"{page}: final approval observations do not match manifest")
    if evidence_observations != expected_observations:
        failures.append(f"{page}: final evidence observations do not match manifest")
    approval_checks = string_values(approval.get("acceptance_checks", []))
    if approval_checks != expected_checks:
        failures.append(f"{page}: final approval acceptance_checks do not match manifest")
    if expected_evidence_contract is not None and approval.get("acceptance_evidence_contract", []) != expected_evidence_contract:
        failures.append(f"{page}: final approval acceptance_evidence_contract does not match manifest")
    if approval.get("manual_gate") != MANUAL_GATE:
        failures.append(
            f"{page}: final approval manual_gate must match manual acceptance contract"
        )
    evidence_items = evidence_entry.get("audit_evidence", [])
    if not isinstance(evidence_items, list):
        failures.append(f"{page}: final evidence audit_evidence must be an array")
        return failures
    expected_check_set = set(expected_checks)
    evidence_by_check: dict[str, dict[str, Any]] = {}
    for index, item in enumerate(evidence_items):
        if not isinstance(item, dict):
            failures.append(f"{page}: final evidence audit_evidence[{index}] must be an object")
            continue
        check = item.get("check")
        if not isinstance(check, str) or not check:
            failures.append(
                f"{page}: final evidence audit_evidence[{index}] check must be a non-empty string"
            )
            continue
        if check not in expected_check_set:
            failures.append(f"{page}: final evidence has unexpected check {check}")
            continue
        if check in evidence_by_check:
            failures.append(f"{page}: final evidence check {check} is duplicated")
            continue
        evidence_by_check[check] = item
    for check in expected_checks:
        item = evidence_by_check.get(check)
        if not isinstance(item, dict):
            failures.append(f"{page}: final evidence missing check {check}")
        elif item.get("passed") is not True:
            failures.append(f"{page}: final evidence check {check} did not pass")
        else:
            failures.extend(final_evidence_item_contract_failures(page, check, item))
    return failures
