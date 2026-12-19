from __future__ import annotations
import argparse
import json
from pathlib import Path
from typing import Any, Protocol
from storybook_manual_acceptance_queue import MANIFEST_PATH, manual_acceptance_queue
from .context import AUDIT_PATH, EVIDENCE_PATH


class CommandRunner(Protocol):
    def __call__(self, command: list[str]) -> int: ...


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser()
    parser.add_argument("--manifest", type=Path, default=MANIFEST_PATH)
    parser.add_argument("--audit", type=Path, default=AUDIT_PATH)
    parser.add_argument("--evidence", type=Path, default=EVIDENCE_PATH)
    parser.add_argument("--page", action="append", default=[])
    return parser.parse_args()


def evidence_allowed_pages(
    manifest_path: Path,
    queue: list[dict[str, Any]],
) -> set[str]:
    allowed = {
        entry.get("page") for entry in queue if isinstance(entry.get("page"), str)
    }
    payload = json.loads(manifest_path.read_text(encoding="utf-8"))
    entries = payload.get("ui", [])
    if not isinstance(entries, list):
        return allowed
    for entry in entries:
        if not isinstance(entry, dict):
            continue
        page = entry.get("page")
        if not isinstance(page, str):
            continue
        if entry.get("acceptance_checks") or entry.get("acceptance_observations"):
            allowed.add(page)
    return allowed


def load_evidence_report(evidence_path: Path) -> Any:
    if not evidence_path.exists():
        return None
    return json.loads(evidence_path.read_text(encoding="utf-8"))


def audit_scenarios_by_page_and_operation(
    audit_path: Path,
) -> dict[tuple[str, str], dict[str, Any]]:
    if not audit_path.exists():
        return {}
    payload = json.loads(audit_path.read_text(encoding="utf-8"))
    scenarios = payload.get("scenarios", [])
    if not isinstance(scenarios, list):
        return {}
    indexed: dict[tuple[str, str], dict[str, Any]] = {}
    for scenario in scenarios:
        if not isinstance(scenario, dict):
            continue
        page = scenario.get("page")
        operation = scenario.get("operation")
        if isinstance(page, str) and isinstance(operation, str):
            indexed[(page, operation)] = scenario
    return indexed


def audit_evidence_for_check(
    check: str,
    scenario: dict[str, Any] | None,
) -> dict[str, Any]:
    evidence: dict[str, Any] = {"check": check}
    if scenario is None:
        evidence["passed"] = False
        return evidence
    evidence["passed"] = scenario.get("passed") is True
    for key in (
        "operation_kind",
        "state",
        "action",
        "event",
        "body_pixel_diff",
        "clipboard_text_len",
    ):
        if key in scenario:
            evidence[key] = scenario[key]
    return evidence


def audit_operation_for_check(check: str) -> str:
    if check == "progress_preview_click":
        return "preview_click"
    return check


def int_value(value: Any) -> int:
    return value if isinstance(value, int) else 0


def checkbox_pointer_evidence_item_failures(
    page: str,
    check: str,
    item: dict[str, Any],
) -> list[str]:
    failures: list[str] = []
    if item.get("operation_kind") != "pointer":
        failures.append(
            f"{page}: manual acceptance evidence {check} must include operation_kind pointer"
        )
    if item.get("action") != "checkbox_toggle":
        failures.append(
            f"{page}: manual acceptance evidence {check} must include action checkbox_toggle"
        )
    if item.get("event") != "checked_changed":
        failures.append(
            f"{page}: manual acceptance evidence {check} must include event checked_changed"
        )
    if int_value(item.get("body_pixel_diff")) <= 0:
        failures.append(
            f"{page}: manual acceptance evidence {check} must include positive body_pixel_diff"
        )
    return failures
