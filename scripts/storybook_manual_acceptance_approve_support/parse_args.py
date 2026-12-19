from __future__ import annotations
import argparse
import json
from pathlib import Path
from typing import Any
from storybook_manual_acceptance_queue import (
    MANIFEST_PATH,
    manual_acceptance_queue,
    require_no_pending_dependencies,
    string_values,
)
from storybook_manual_acceptance_metadata import validate_approval_metadata
from storybook_manual_acceptance_smoke import (
    EVIDENCE_PATH,
    manual_acceptance_evidence_report_failures,
)
from .context import APPROVAL_LOG_PATH, LEDGER_PATH


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser()
    parser.add_argument("--manifest", type=Path, default=MANIFEST_PATH)
    parser.add_argument("--ledger", type=Path, default=LEDGER_PATH)
    parser.add_argument("--evidence", type=Path, default=EVIDENCE_PATH)
    parser.add_argument("--approval-log", type=Path, default=APPROVAL_LOG_PATH)
    parser.add_argument("--page", action="append", required=True)
    parser.add_argument("--dry-run", action="store_true")
    return parser.parse_args()


def enforce_single_pending_page(manifest_path: Path, pages: set[str]) -> None:
    if len(pages) != 1:
        raise ValueError("manual acceptance must be applied one page at a time")


def enforce_next_pending_page(manifest_path: Path, pages: set[str]) -> None:
    page = next(iter(pages))
    queue = manual_acceptance_queue(manifest_path)
    queue_pages = {entry.get("page") for entry in queue if isinstance(entry.get("page"), str)}
    if page not in queue_pages:
        raise ValueError(f"manual acceptance page is not pending in manifest: {page}")
    for entry in queue:
        next_page = entry.get("page")
        if isinstance(next_page, str):
            if page != next_page:
                raise ValueError(
                    f"manual acceptance must follow order; next pending page is {next_page}"
                )
            require_no_pending_dependencies(entry, queue)
            return


def approval_allowed_pages(
    manifest_path: Path,
    queue_by_page: dict[Any, dict[str, Any]],
) -> set[str]:
    allowed = {page for page in queue_by_page if isinstance(page, str)}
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


def manual_acceptance_approval_failures(
    manifest_path: Path,
    approval_log_path: Path,
    pages: set[str],
) -> list[str]:
    if not approval_log_path.exists():
        return [f"{approval_log_path}: approval log is missing"]
    approvals = json.loads(approval_log_path.read_text(encoding="utf-8"))
    if not isinstance(approvals, list):
        return [f"{approval_log_path}: approval log must be an array"]
    queue_by_page = {
        entry.get("page"): entry
        for entry in manual_acceptance_queue(manifest_path)
        if isinstance(entry.get("page"), str)
    }
    allowed_pages = approval_allowed_pages(manifest_path, queue_by_page)
    future_pending_pages = set(queue_by_page) - pages
    failures: list[str] = []
    approvals_by_page: dict[str, dict[str, Any]] = {}
    for index, approval in enumerate(approvals):
        if not isinstance(approval, dict):
            failures.append(f"user approval[{index}]: entry must be an object")
            continue
        page = approval.get("page")
        if not isinstance(page, str) or not page:
            failures.append(f"user approval[{index}]: page must be a non-empty string")
            continue
        if page in approvals_by_page:
            failures.append(f"{page}: user approval entry is duplicated")
            continue
        if page in future_pending_pages:
            failures.append(f"{page}: user approval has future pending page")
            continue
        if page not in allowed_pages:
            failures.append(f"{page}: user approval has unexpected page")
            continue
        approvals_by_page[page] = approval
    for page in sorted(pages):
        entry = approvals_by_page.get(page)
        if not isinstance(entry, dict):
            failures.append(f"{page}: user approval entry is missing")
            continue
        if entry.get("approved") is not True:
            failures.append(f"{page}: user approval must set approved=true")
        approved_by = entry.get("approved_by")
        approved_at = entry.get("approved_at")
        try:
            validate_approval_metadata(
                approved_by if isinstance(approved_by, str) else "",
                approved_at if isinstance(approved_at, str) else "",
            )
        except ValueError as error:
            failures.append(f"{page}: user approval {error}")
        queue_entry = queue_by_page.get(page)
        if not isinstance(queue_entry, dict):
            failures.append(f"{page}: user approval page is not pending in manifest")
            continue
        if entry.get("command") != queue_entry.get("command"):
            failures.append(f"{page}: user approval command does not match queue")
        if entry.get("smoke_command") != queue_entry.get("smoke_command"):
            failures.append(f"{page}: user approval smoke_command does not match queue")
        if entry.get("minimum_observation_frames") != queue_entry.get(
            "minimum_observation_frames"
        ):
            failures.append(
                f"{page}: user approval minimum_observation_frames does not match queue"
            )
        expected_checks = string_values(queue_entry.get("acceptance_checks", []))
        actual_checks = string_values(entry.get("acceptance_checks", []))
        if actual_checks != expected_checks:
            failures.append(f"{page}: user approval acceptance_checks do not match queue")
        expected_observations = string_values(
            queue_entry.get("acceptance_observations", [])
        )
        actual_observations = string_values(entry.get("acceptance_observations", []))
        if actual_observations != expected_observations:
            failures.append(
                f"{page}: user approval acceptance_observations do not match queue"
            )
        expected_evidence_contract = queue_entry.get("acceptance_evidence_contract", [])
        actual_evidence_contract = entry.get("acceptance_evidence_contract", [])
        if actual_evidence_contract != expected_evidence_contract:
            failures.append(
                f"{page}: user approval acceptance_evidence_contract does not match queue"
            )
        if entry.get("manual_gate") != queue_entry.get("manual_gate"):
            failures.append(f"{page}: user approval manual_gate does not match queue")
    return failures
