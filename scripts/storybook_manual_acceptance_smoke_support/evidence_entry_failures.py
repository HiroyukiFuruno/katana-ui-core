from __future__ import annotations
import subprocess
from pathlib import Path
from typing import Any, Protocol
from storybook_manual_acceptance_queue import MANIFEST_PATH, manual_acceptance_queue
from .acceptance_contract_failures import manual_acceptance_smoke_failures, write_evidence_report
from .checkbox_pointer_contract_failures import string_values
from .command_runner import evidence_allowed_pages, load_evidence_report, parse_args
from .progress_evidence_item_failures import evidence_item_contract_failures


def evidence_entry_failures(
    queue_entry: dict[str, Any],
    evidence_entry: dict[str, Any],
) -> list[str]:
    page = queue_entry.get("page", "<missing>")
    failures: list[str] = []
    if evidence_entry.get("command") != queue_entry.get("command"):
        failures.append(f"{page}: manual acceptance evidence command does not match queue")
    if evidence_entry.get("smoke_command") != queue_entry.get("smoke_command"):
        failures.append(f"{page}: manual acceptance evidence smoke_command does not match queue")
    if evidence_entry.get("minimum_observation_frames") != queue_entry.get(
        "minimum_observation_frames"
    ):
        failures.append(
            f"{page}: manual acceptance evidence minimum_observation_frames does not match queue"
        )
    expected_observations = string_values(queue_entry.get("acceptance_observations", []))
    actual_observations = string_values(evidence_entry.get("acceptance_observations", []))
    if actual_observations != expected_observations:
        failures.append(f"{page}: manual acceptance evidence observations do not match queue")
    expected_checks = string_values(queue_entry.get("acceptance_checks", []))
    expected_check_set = set(expected_checks)
    actual_evidence = evidence_entry.get("audit_evidence", [])
    if not isinstance(actual_evidence, list):
        failures.append(f"{page}: manual acceptance audit_evidence must be an array")
        return failures
    actual_by_check: dict[str, dict[str, Any]] = {}
    for index, item in enumerate(actual_evidence):
        if not isinstance(item, dict):
            failures.append(f"{page}: manual acceptance audit_evidence[{index}] must be an object")
            continue
        check = item.get("check")
        if not isinstance(check, str) or not check:
            failures.append(
                f"{page}: manual acceptance audit_evidence[{index}] check must be a non-empty string"
            )
            continue
        if check in actual_by_check:
            failures.append(
                f"{page}: manual acceptance evidence check {check} is duplicated"
            )
            continue
        if check not in expected_check_set:
            failures.append(
                f"{page}: manual acceptance evidence has unexpected check {check}"
            )
            continue
        actual_by_check[check] = item
    for check in expected_checks:
        item = actual_by_check.get(check)
        if not isinstance(item, dict):
            failures.append(f"{page}: manual acceptance evidence missing check {check}")
            continue
        if item.get("passed") is not True:
            failures.append(f"{page}: manual acceptance evidence check {check} did not pass")
        else:
            failures.extend(evidence_item_contract_failures(page, check, item))
    return failures


def manual_acceptance_evidence_report_failures(
    manifest_path: Path,
    evidence_path: Path,
    pages: set[str] | None = None,
) -> list[str]:
    queue_all = manual_acceptance_queue(manifest_path)
    queue = [entry for entry in queue_all if not pages or entry.get("page") in pages]
    evidence = load_evidence_report(evidence_path)
    if not isinstance(evidence, list):
        return ["manual acceptance evidence report must be an array"]
    allowed_pages = evidence_allowed_pages(manifest_path, queue_all)
    future_pending_pages = {
        entry.get("page")
        for entry in queue_all
        if pages and isinstance(entry.get("page"), str) and entry.get("page") not in pages
    }
    failures: list[str] = []
    evidence_by_page: dict[str, dict[str, Any]] = {}
    for index, entry in enumerate(evidence):
        if not isinstance(entry, dict):
            failures.append(f"manual acceptance evidence[{index}]: entry must be an object")
            continue
        page = entry.get("page")
        if not isinstance(page, str) or not page:
            failures.append(
                f"manual acceptance evidence[{index}]: page must be a non-empty string"
            )
            continue
        if page in future_pending_pages:
            failures.append(f"{page}: manual acceptance evidence has future pending page")
            continue
        if page not in allowed_pages:
            failures.append(f"{page}: manual acceptance evidence has unexpected page")
            continue
        if page in evidence_by_page:
            failures.append(
                f"{page}: manual acceptance evidence report entry is duplicated"
            )
            continue
        evidence_by_page[page] = entry
    for queue_entry in queue:
        page = queue_entry.get("page")
        if not isinstance(page, str):
            continue
        evidence_entry = evidence_by_page.get(page)
        if not isinstance(evidence_entry, dict):
            failures.append(f"{page}: manual acceptance evidence report entry is missing")
            continue
        failures.extend(evidence_entry_failures(queue_entry, evidence_entry))
    return failures


def main() -> int:
    args = parse_args()
    failures = manual_acceptance_smoke_failures(
        args.manifest,
        lambda command: subprocess.run(command, check=False).returncode,
        set(args.page),
        args.audit,
    )
    if failures:
        print("storybook manual acceptance smoke failed")
        for failure in failures:
            print(f"- {failure}")
        return 1
    pages = set(args.page)
    write_evidence_report(args.manifest, args.audit, args.evidence, pages)
    evidence_failures = manual_acceptance_evidence_report_failures(
        args.manifest,
        args.evidence,
        pages,
    )
    if evidence_failures:
        print("storybook manual acceptance evidence failed")
        for failure in evidence_failures:
            print(f"- {failure}")
        return 1
    print("storybook manual acceptance smoke passed")
    return 0
