from __future__ import annotations
from typing import Any
import json
from pathlib import Path
from storybook_manual_acceptance_queue import MANIFEST_PATH, MANUAL_GATE, manual_acceptance_queue
from storybook_manual_acceptance_approve import APPROVAL_LOG_PATH
from storybook_manual_acceptance_smoke import EVIDENCE_PATH
from .final_approval_evidence_failures import (
    final_approval_evidence_failures,
    ledger_pending_failures,
    ledger_required_page_for_ui,
    priority_order_pending_failures,
    split_markdown_row,
)
from .ledger_path import REQUIRED_MANUAL_ACCEPTANCE_PAGES
from .manual_acceptance_target_sync_failures import (
    acceptance_checks_by_page,
    acceptance_observations_by_page,
    manual_acceptance_target_sync_failures,
)
from .parse_args import (
    evidence_contract_by_page,
    minimum_observation_frames_by_page,
    parse_args,
    string_field_by_page,
)


def ledger_verified_failures(ledger_path: Path) -> list[str]:
    if not ledger_path.exists():
        return [f"{ledger_path}: ledger is missing"]
    required_pages = set(REQUIRED_MANUAL_ACCEPTANCE_PAGES)
    main_seen: set[str] = set()
    failures: list[str] = []
    for line_number, line in enumerate(ledger_path.read_text(encoding="utf-8").splitlines(), start=1):
        if not line.startswith("|"):
            continue
        cells = split_markdown_row(line)
        if len(cells) < 6:
            continue
        ui = cells[1].strip()
        page = ledger_required_page_for_ui(ui, required_pages)
        if page is None:
            continue
        if ui == page:
            main_seen.add(page)
        status = cells[-1].strip()
        if status != "実証済み":
            failures.append(
                f"{ui}: ledger manual acceptance must be 実証済み at line {line_number}"
            )
    for page in sorted(required_pages - main_seen):
        failures.append(f"{page}: ledger manual acceptance row is missing")
    return failures


def manifest_shape_failures(manifest_path: Path) -> list[str]:
    if not manifest_path.exists():
        return [f"{manifest_path}: manifest is missing"]
    payload = json.loads(manifest_path.read_text(encoding="utf-8"))
    entries: Any = payload.get("ui")
    if not isinstance(entries, list):
        return [f"{manifest_path}: ui must be a list"]
    failures: list[str] = []
    for index, entry in enumerate(entries):
        if not isinstance(entry, dict):
            failures.append(f"{manifest_path}: ui[{index}] must be an object")
            continue
        page = entry.get("page")
        if not isinstance(page, str) or not page:
            failures.append(f"{manifest_path}: ui[{index}].page must be a non-empty string")
        gaps = entry.get("gaps", [])
        if not isinstance(gaps, list):
            label = page if isinstance(page, str) and page else f"ui[{index}]"
            failures.append(f"{manifest_path}: {label}.gaps must be a list")
    return failures


def manual_acceptance_final_gate_failures(
    manifest_path: Path,
    ledger_path: Path | None = None,
    approval_log_path: Path | None = None,
    evidence_path: Path | None = None,
    priority_order_path: Path | None = None,
) -> list[str]:
    manifest_failures = manifest_shape_failures(manifest_path)
    if manifest_failures:
        return manifest_failures

    failures: list[str] = []
    try:
        queue = manual_acceptance_queue(manifest_path)
    except ValueError as error:
        return [f"manifest manual acceptance queue invalid: {error}"]
    pending_pages: list[str] = []
    for entry in queue:
        page = entry.get("page")
        if isinstance(page, str):
            pending_pages.append(page)
            failures.append(f"{page}: manual acceptance is still pending")
        else:
            failures.append("unknown page: manual acceptance is still pending")
    if priority_order_path is not None and pending_pages:
        failures.extend(priority_order_pending_failures(priority_order_path, pending_pages))
    if ledger_path is not None:
        failures.extend(ledger_pending_failures(ledger_path))
    if (
        not failures
        and not pending_pages
        and approval_log_path == APPROVAL_LOG_PATH
        and evidence_path == EVIDENCE_PATH
    ):
        return failures
    if not failures and approval_log_path is not None and evidence_path is not None:
        manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
        if ledger_path is not None:
            failures.extend(ledger_verified_failures(ledger_path))
        failures.extend(manual_acceptance_target_sync_failures(manifest))
        failures.extend(
            final_approval_evidence_failures(
                approval_log_path,
                evidence_path,
                acceptance_checks_by_page(manifest),
                acceptance_observations_by_page(manifest),
                minimum_observation_frames_by_page(manifest),
                string_field_by_page(manifest, "command"),
                string_field_by_page(manifest, "smoke_command"),
                evidence_contract_by_page(manifest),
            )
        )
    return failures


def main() -> int:
    args = parse_args()
    failures = manual_acceptance_final_gate_failures(
        args.manifest,
        args.ledger,
        args.approval_log,
        args.evidence,
        args.priority_order,
    )
    if failures:
        print("storybook manual acceptance final gate failed")
        for failure in failures:
            print(f"- {failure}")
        return 1
    print("storybook manual acceptance final gate passed")
    return 0
