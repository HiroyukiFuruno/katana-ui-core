from __future__ import annotations
from typing import Any
from storybook_manual_acceptance_queue import OPEN_WINDOW_PREFIX
from .ledger_path import (
    REQUIRED_MANUAL_ACCEPTANCE_CHECKS,
    REQUIRED_MANUAL_ACCEPTANCE_DEPENDENCIES,
    REQUIRED_MANUAL_ACCEPTANCE_FRAMES,
    REQUIRED_MANUAL_ACCEPTANCE_LAYERS,
    REQUIRED_MANUAL_ACCEPTANCE_OPERATIONS,
    REQUIRED_MANUAL_ACCEPTANCE_ORDER,
    REQUIRED_MANUAL_ACCEPTANCE_PAGES,
)
from .parse_args import is_manual_acceptance_target, string_values
from .required_manual_acceptance_evidence_contract import (
    REQUIRED_MANUAL_ACCEPTANCE_EVIDENCE_CONTRACT,
    REQUIRED_MANUAL_ACCEPTANCE_OBSERVATIONS,
)


def manual_acceptance_target_sync_failures(manifest: dict[str, Any]) -> list[str]:
    entries = manifest.get("ui", [])
    if not isinstance(entries, list):
        return []
    required_pages = set(REQUIRED_MANUAL_ACCEPTANCE_PAGES)
    entries_by_page = {}
    target_entries_by_page = {}
    for entry in entries:
        if not isinstance(entry, dict):
            continue
        page = entry.get("page")
        if not isinstance(page, str):
            continue
        entries_by_page[page] = entry
        if page in required_pages or is_manual_acceptance_target(entry):
            target_entries_by_page[page] = entry
    actual = set(target_entries_by_page)
    expected = required_pages
    failures: list[str] = []
    for page in sorted(expected - actual):
        failures.append(f"{page}: required manual acceptance target is missing from manifest")
    for page in sorted(actual - expected):
        failures.append(f"{page}: manifest has unexpected manual acceptance target")
    for page in REQUIRED_MANUAL_ACCEPTANCE_PAGES:
        entry = entries_by_page.get(page)
        if not isinstance(entry, dict):
            continue
        if entry.get("audit_status") != "verified":
            failures.append(
                f"{page}: manifest audit_status must be verified after manual acceptance"
            )
        expected_order = REQUIRED_MANUAL_ACCEPTANCE_ORDER[page]
        if entry.get("manual_acceptance_order") != expected_order:
            failures.append(
                f"{page}: manifest manual_acceptance_order must be {expected_order}"
            )
        expected_depends_on = REQUIRED_MANUAL_ACCEPTANCE_DEPENDENCIES[page]
        if string_values(entry.get("depends_on", [])) != expected_depends_on:
            failures.append(
                f"{page}: manifest depends_on must match manual acceptance dependency order: {', '.join(expected_depends_on)}"
            )
        expected_layer = REQUIRED_MANUAL_ACCEPTANCE_LAYERS[page]
        if entry.get("dependency_layer") != expected_layer:
            failures.append(f"{page}: manifest dependency_layer must be {expected_layer}")
        expected_operations = REQUIRED_MANUAL_ACCEPTANCE_OPERATIONS[page]
        if string_values(entry.get("required_operations", [])) != expected_operations:
            failures.append(
                f"{page}: manifest required_operations must match manual acceptance contract: {', '.join(expected_operations)}"
            )
        expected_frames = REQUIRED_MANUAL_ACCEPTANCE_FRAMES[page]
        if entry.get("minimum_observation_frames") != expected_frames:
            failures.append(
                f"{page}: manifest minimum_observation_frames must be {expected_frames}"
            )
        expected_command = f"{OPEN_WINDOW_PREFIX} {page}"
        if entry.get("command") != expected_command:
            failures.append(
                f"{page}: manifest command must match manual acceptance contract"
            )
        expected_smoke_command = f"{OPEN_WINDOW_PREFIX} {expected_frames} {page}"
        if entry.get("smoke_command") != expected_smoke_command:
            failures.append(
                f"{page}: manifest smoke_command must match manual acceptance contract"
            )
        expected_checks = REQUIRED_MANUAL_ACCEPTANCE_CHECKS.get(page)
        if expected_checks is not None and string_values(entry.get("acceptance_checks", [])) != expected_checks:
            failures.append(
                f"{page}: manifest acceptance_checks must match manual acceptance contract: {', '.join(expected_checks)}"
            )
        expected_observations = REQUIRED_MANUAL_ACCEPTANCE_OBSERVATIONS.get(page)
        if expected_observations is not None and string_values(entry.get("acceptance_observations", [])) != expected_observations:
            failures.append(
                f"{page}: manifest acceptance_observations must match manual acceptance contract: {'; '.join(expected_observations)}"
            )
        expected_evidence_contract = REQUIRED_MANUAL_ACCEPTANCE_EVIDENCE_CONTRACT.get(page)
        if expected_evidence_contract is not None and entry.get("acceptance_evidence_contract", []) != expected_evidence_contract:
            failures.append(
                f"{page}: manifest acceptance_evidence_contract must match manual acceptance contract"
            )
        if not string_values(entry.get("acceptance_checks", [])):
            failures.append(f"{page}: manifest acceptance_checks must not be empty")
        if not string_values(entry.get("acceptance_observations", [])):
            failures.append(f"{page}: manifest acceptance_observations must not be empty")
    return failures


def manifest_string_list_by_page(manifest: dict[str, Any], key: str) -> dict[str, list[str]]:
    entries = manifest.get("ui", [])
    if not isinstance(entries, list):
        return {}
    values_by_page: dict[str, list[str]] = {}
    for entry in entries:
        if not isinstance(entry, dict):
            continue
        page = entry.get("page")
        if isinstance(page, str):
            values_by_page[page] = string_values(entry.get(key, []))
    return values_by_page


def acceptance_checks_by_page(manifest: dict[str, Any]) -> dict[str, list[str]]:
    return manifest_string_list_by_page(manifest, "acceptance_checks")


def acceptance_observations_by_page(manifest: dict[str, Any]) -> dict[str, list[str]]:
    return manifest_string_list_by_page(manifest, "acceptance_observations")


def int_value(value: Any) -> int:
    return value if isinstance(value, int) else 0


def checkbox_pointer_final_evidence_failures(
    page: str,
    check: str,
    item: dict[str, Any],
) -> list[str]:
    failures: list[str] = []
    if item.get("operation_kind") != "pointer":
        failures.append(
            f"{page}: final evidence {check} must include operation_kind pointer"
        )
    if item.get("action") != "checkbox_toggle":
        failures.append(
            f"{page}: final evidence {check} must include action checkbox_toggle"
        )
    if item.get("event") != "checked_changed":
        failures.append(
            f"{page}: final evidence {check} must include event checked_changed"
        )
    if int_value(item.get("body_pixel_diff")) <= 0:
        failures.append(
            f"{page}: final evidence {check} must include positive body_pixel_diff"
        )
    return failures
