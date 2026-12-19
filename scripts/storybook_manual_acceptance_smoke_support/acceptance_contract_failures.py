from __future__ import annotations
import json
import shlex
from pathlib import Path
from typing import Any, Protocol
from storybook_manual_acceptance_queue import MANIFEST_PATH, manual_acceptance_queue
from .checkbox_pointer_contract_failures import acceptance_audit_failures, string_values
from .command_runner import (
    CommandRunner,
    audit_evidence_for_check,
    audit_operation_for_check,
    audit_scenarios_by_page_and_operation,
)


def acceptance_contract_failures(entry: dict[str, Any]) -> list[str]:
    page = entry.get("page")
    if not isinstance(page, str):
        return []
    failures: list[str] = []
    checks = entry.get("acceptance_checks")
    if not isinstance(checks, list) or not string_values(checks):
        failures.append(f"{page}: acceptance_checks must be a non-empty list")
    observations = entry.get("acceptance_observations")
    if not isinstance(observations, list) or not string_values(observations):
        failures.append(f"{page}: acceptance_observations must be a non-empty list")
    frames = entry.get("minimum_observation_frames")
    if not isinstance(frames, int) or frames <= 0:
        failures.append(f"{page}: minimum_observation_frames must be a positive integer")
    return failures


def manual_acceptance_smoke_failures(
    manifest_path: Path,
    runner: CommandRunner,
    pages: set[str] | None = None,
    audit_path: Path | None = None,
) -> list[str]:
    failures: list[str] = []
    audit = audit_scenarios_by_page_and_operation(audit_path) if audit_path else None
    for entry in manual_acceptance_queue(manifest_path):
        page = entry.get("page")
        if not isinstance(page, str):
            failures.append("manual acceptance queue entry is missing page")
            continue
        if pages and page not in pages:
            continue
        failures.extend(acceptance_contract_failures(entry))
        if audit is not None:
            failures.extend(acceptance_audit_failures(entry, audit))
        command = entry.get("smoke_command")
        if not isinstance(command, str) or not command.strip():
            failures.append(f"{page}: smoke_command is missing")
            continue
        result = runner(shlex.split(command))
        if result != 0:
            failures.append(f"{page}: smoke_command failed with exit code {result}")
    return failures


def manual_acceptance_evidence_report(
    manifest_path: Path,
    audit_path: Path,
    pages: set[str] | None = None,
) -> list[dict[str, Any]]:
    audit = audit_scenarios_by_page_and_operation(audit_path)
    report: list[dict[str, Any]] = []
    for entry in manual_acceptance_queue(manifest_path):
        page = entry.get("page")
        if not isinstance(page, str):
            continue
        if pages and page not in pages:
            continue
        checks = string_values(entry.get("acceptance_checks", []))
        report.append(
            {
                "page": page,
                "command": entry.get("command"),
                "smoke_command": entry.get("smoke_command"),
                "minimum_observation_frames": entry.get("minimum_observation_frames"),
                "acceptance_observations": string_values(
                    entry.get("acceptance_observations", [])
                ),
                "audit_evidence": [
                    audit_evidence_for_check(
                        check,
                        audit.get((page, audit_operation_for_check(check))),
                    )
                    for check in checks
                ],
            }
        )
    return report


def write_evidence_report(
    manifest_path: Path,
    audit_path: Path,
    evidence_path: Path,
    pages: set[str] | None = None,
) -> None:
    report = manual_acceptance_evidence_report(manifest_path, audit_path, pages)
    evidence_path.parent.mkdir(parents=True, exist_ok=True)
    evidence_path.write_text(
        json.dumps(report, ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
    )
