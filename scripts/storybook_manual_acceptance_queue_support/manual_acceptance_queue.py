from __future__ import annotations
import json
from pathlib import Path
from typing import Any
from .context import MANUAL_GATE, OPEN_WINDOW_PREFIX
from .parse_args import (
    format_queue_entry,
    manual_acceptance_order,
    minimum_observation_frames,
    optional_evidence_contract,
    parse_args,
    require_pending_audit_status,
    required_string,
    required_unique_string_list,
    smoke_command,
    string_values,
)


def manual_acceptance_queue(manifest_path: Path) -> list[dict[str, Any]]:
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    entries = manifest.get("ui", [])
    if not isinstance(entries, list):
        return []
    queue: list[dict[str, Any]] = []
    for entry in entries:
        if not isinstance(entry, dict):
            continue
        page = entry.get("page")
        gaps = entry.get("gaps", [])
        if not isinstance(page, str) or not isinstance(gaps, list):
            continue
        if not any(
            isinstance(gap, str) and "manual_acceptance_pending" in gap for gap in gaps
        ):
            continue
        require_pending_audit_status(entry, page)
        order = manual_acceptance_order(entry, page)
        dependency_layer = required_string(entry, "dependency_layer", page)
        depends_on = required_unique_string_list(
            entry,
            "depends_on",
            page,
            allow_empty=True,
        )
        operations = required_unique_string_list(entry, "required_operations", page)
        acceptance_checks = required_unique_string_list(
            entry,
            "acceptance_checks",
            page,
        )
        acceptance_observations = required_unique_string_list(
            entry,
            "acceptance_observations",
            page,
        )
        evidence_contract = optional_evidence_contract(entry, page)
        frames = minimum_observation_frames(entry, page)
        queue.append(
            {
                "page": page,
                "audit_status": entry.get("audit_status"),
                "manual_acceptance_order": order,
                "dependency_layer": dependency_layer,
                "depends_on": depends_on,
                "required_operations": operations,
                "command": f"{OPEN_WINDOW_PREFIX} {page}",
                "smoke_command": smoke_command(page, frames),
                "minimum_observation_frames": frames,
                "acceptance_checks": acceptance_checks,
                "acceptance_observations": acceptance_observations,
                "acceptance_evidence_contract": evidence_contract,
                "manual_gate": MANUAL_GATE,
                "gaps": [gap for gap in gaps if isinstance(gap, str)],
            }
        )
    return sorted(queue, key=lambda item: item["manual_acceptance_order"])


def main() -> int:
    args = parse_args()
    queue = manual_acceptance_queue(args.manifest)
    if args.json:
        print(json.dumps(queue, ensure_ascii=False, indent=2))
        return 0
    for entry in queue:
        print(format_queue_entry(entry))
    return 0


def require_no_pending_dependencies(
    entry: dict[str, Any],
    queue: list[dict[str, Any]],
) -> None:
    pending_pages = {str(item.get("page", "")) for item in queue}
    pending_dependencies = [
        dependency
        for dependency in string_values(entry.get("depends_on", []))
        if dependency in pending_pages
    ]
    if pending_dependencies:
        page = str(entry.get("page", "<unknown>"))
        raise ValueError(
            f"{page} depends on pending pages: {', '.join(pending_dependencies)}"
        )
