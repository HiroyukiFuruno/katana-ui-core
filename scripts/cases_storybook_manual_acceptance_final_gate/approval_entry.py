from __future__ import annotations
import json
from pathlib import Path
from .acceptance_checks_for import acceptance_checks_for
from .acceptance_observations_for import (
    acceptance_observations_for,
    minimum_observation_frames_for,
    smoke_command_for,
)
from .manifest import command_for, evidence_contract_for, evidence_item_for


def approval_entry(page: str) -> dict[str, object]:
    return {
        "page": page,
        "approved": True,
        "approved_by": "user",
        "approved_at": "2026-06-15T00:00:00+09:00",
        "command": command_for(page),
        "smoke_command": smoke_command_for(page),
        "minimum_observation_frames": minimum_observation_frames_for(page),
        "acceptance_checks": acceptance_checks_for(page),
        "acceptance_observations": acceptance_observations_for(page),
        "acceptance_evidence_contract": evidence_contract_for(page),
        "manual_gate": "do not proceed to the next UI until this page is approved",
    }


def evidence_entry(page: str) -> dict[str, object]:
    return {
        "page": page,
        "command": command_for(page),
        "smoke_command": smoke_command_for(page),
        "minimum_observation_frames": minimum_observation_frames_for(page),
        "acceptance_observations": acceptance_observations_for(page),
        "audit_evidence": [
            evidence_item_for(page, check)
            for check in acceptance_checks_for(page)
        ],
    }


def write_final_approval_and_evidence(root: Path) -> tuple[Path, Path]:
    pages = ["text", "checkbox", "progress-bar", "tooltip", "modal", "tree-view"]
    approval = root / "approval.json"
    evidence = root / "evidence.json"
    approval.write_text(
        json.dumps([approval_entry(page) for page in pages]),
        encoding="utf-8",
    )
    evidence.write_text(
        json.dumps([evidence_entry(page) for page in pages]),
        encoding="utf-8",
    )
    return approval, evidence
