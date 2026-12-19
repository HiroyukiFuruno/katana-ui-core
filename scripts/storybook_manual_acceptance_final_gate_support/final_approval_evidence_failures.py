from __future__ import annotations
from pathlib import Path
from storybook_manual_acceptance_metadata import validate_approval_metadata
from .final_approval_matches_evidence_failures import final_approval_matches_evidence_failures
from .ledger_path import REQUIRED_MANUAL_ACCEPTANCE_PAGES
from .parse_args import (
    load_json_array,
    required_page_order_failures,
    string_values,
    unique_entries_by_required_page,
)


def final_approval_evidence_failures(
    approval_log_path: Path,
    evidence_path: Path,
    expected_checks_by_page: dict[str, list[str]] | None = None,
    expected_observations_by_page: dict[str, list[str]] | None = None,
    expected_frames_by_page: dict[str, int] | None = None,
    expected_commands_by_page: dict[str, str] | None = None,
    expected_smoke_commands_by_page: dict[str, str] | None = None,
    expected_evidence_contract_by_page: dict[str, list[dict[str, str]]] | None = None,
) -> list[str]:
    approvals = load_json_array(approval_log_path, "approval log")
    evidence = load_json_array(evidence_path, "manual acceptance evidence")
    failures: list[str] = []
    if isinstance(approvals, list):
        failures.extend(required_page_order_failures(approvals, "final approval"))
        approvals_by_page, approval_page_failures = unique_entries_by_required_page(
            approvals,
            "final approval",
        )
        failures.extend(approval_page_failures)
    else:
        failures.append(approvals)
        approvals_by_page = {}
    if isinstance(evidence, list):
        failures.extend(required_page_order_failures(evidence, "final evidence"))
        evidence_by_page, evidence_page_failures = unique_entries_by_required_page(
            evidence,
            "final evidence",
        )
        failures.extend(evidence_page_failures)
    else:
        failures.append(evidence)
        evidence_by_page = {}
    for page in REQUIRED_MANUAL_ACCEPTANCE_PAGES:
        approval = approvals_by_page.get(page)
        evidence_entry = evidence_by_page.get(page)
        if not isinstance(approval, dict):
            failures.append(f"{page}: final approval entry is missing")
            continue
        if approval.get("approved") is not True:
            failures.append(f"{page}: final approval must set approved=true")
        approved_by = approval.get("approved_by")
        approved_at = approval.get("approved_at")
        try:
            validate_approval_metadata(
                approved_by if isinstance(approved_by, str) else "",
                approved_at if isinstance(approved_at, str) else "",
            )
        except ValueError as error:
            failures.append(f"{page}: final approval {error}")
        if not isinstance(evidence_entry, dict):
            failures.append(f"{page}: final evidence entry is missing")
            continue
        failures.extend(
            final_approval_matches_evidence_failures(
                page,
                approval,
                evidence_entry,
                expected_checks_by_page.get(page, [])
                if expected_checks_by_page is not None
                else string_values(approval.get("acceptance_checks", [])),
                expected_observations_by_page.get(page, [])
                if expected_observations_by_page is not None
                else string_values(approval.get("acceptance_observations", [])),
                expected_frames_by_page.get(page)
                if expected_frames_by_page is not None
                else None,
                expected_commands_by_page.get(page)
                if expected_commands_by_page is not None
                else None,
                expected_smoke_commands_by_page.get(page)
                if expected_smoke_commands_by_page is not None
                else None,
                expected_evidence_contract_by_page.get(page)
                if expected_evidence_contract_by_page is not None
                else None,
            )
        )
    return failures


def ledger_required_page_for_ui(ui: str, required_pages: set[str]) -> str | None:
    for page in required_pages:
        if ui == page or ui.startswith(f"{page} follow-up"):
            return page
    return None


def split_markdown_row(line: str) -> list[str]:
    body = line.strip()
    if body.startswith("|"):
        body = body[1:]
    if body.endswith("|"):
        body = body[:-1]
    return body.split("|")


def ledger_pending_failures(ledger_path: Path) -> list[str]:
    if not ledger_path.exists():
        return [f"{ledger_path}: ledger is missing"]
    failures: list[str] = []
    for line_number, line in enumerate(ledger_path.read_text(encoding="utf-8").splitlines(), start=1):
        if not line.startswith("|") or "manual_acceptance_pending" not in line:
            continue
        cells = split_markdown_row(line)
        page = cells[1].strip() if len(cells) > 1 else "<unknown>"
        failures.append(f"{page}: ledger manual acceptance is still pending at line {line_number}")
    return failures


def priority_order_pending_failures(
    priority_order_path: Path,
    pending_pages: list[str],
) -> list[str]:
    if not priority_order_path.exists():
        return [f"{priority_order_path}: priority order is missing"]
    rows_by_page: dict[str, list[str]] = {}
    for line in priority_order_path.read_text(encoding="utf-8").splitlines():
        if not line.startswith("| SB-"):
            continue
        cells = [cell.strip() for cell in split_markdown_row(line)]
        if len(cells) < 6:
            continue
        page = cells[1].strip("`")
        rows_by_page[page] = cells
    failures: list[str] = []
    for page in pending_pages:
        cells = rows_by_page.get(page)
        if cells is None:
            failures.append(f"{page}: priority order row is missing")
            continue
        dod_status = cells[4].strip()
        next_action = cells[5].strip()
        if dod_status == "完了":
            failures.append(
                f"{page}: priority order DoD status must not be 完了 while manual acceptance is pending"
            )
        if next_action == "完了":
            failures.append(
                f"{page}: priority order next action must not be 完了 while manual acceptance is pending"
            )
    return failures
