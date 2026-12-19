from __future__ import annotations
import json
from pathlib import Path
from .evidence_item_for import (
    acceptance_checks_for,
    acceptance_observations_for,
    evidence_item_for,
    text_evidence_contract,
    write_manifest,
)


def write_blocked_manifest(root: Path) -> Path:
    manifest = root / "manifest.json"
    manifest.write_text(
        json.dumps(
            {
                "ui": [
                    {
                        "page": "checkbox",
                        "audit_status": "partial",
                        "manual_acceptance_order": 10,
                        "dependency_layer": "binary-choice-state-display",
                        "depends_on": ["text"],
                        "required_operations": ["pointer", "keyboard"],
                        "minimum_observation_frames": 1,
                        "acceptance_checks": ["checkbox_pointer_checks_both_rows"],
                        "acceptance_observations": ["both checked"],
                        "gaps": ["manual_acceptance_pending: checkbox pending"],
                    },
                    {
                        "page": "text",
                        "audit_status": "partial",
                        "manual_acceptance_order": 20,
                        "dependency_layer": "foundation-text-selection",
                        "depends_on": [],
                        "required_operations": ["pointer", "drag", "keyboard"],
                        "minimum_observation_frames": 1,
                        "acceptance_checks": [
                            "text_drag_selection",
                            "text_keyboard_copy",
                            "text_zero_distance_drag_no_selection",
                        ],
                        "acceptance_observations": [
                            "drag text",
                            "copy text",
                            "zero distance drag no-op",
                        ],
                        "acceptance_evidence_contract": text_evidence_contract(),
                        "gaps": ["manual_acceptance_pending: text pending"],
                    },
                ]
            }
        ),
        encoding="utf-8",
    )
    return manifest


def write_manifest_with_text_already_verified(root: Path) -> Path:
    manifest = write_manifest(root)
    payload = json.loads(manifest.read_text(encoding="utf-8"))
    text = next(item for item in payload["ui"] if item["page"] == "text")
    text["audit_status"] = "verified"
    text["gaps"] = []
    manifest.write_text(json.dumps(payload), encoding="utf-8")
    return manifest


def command_for(page: str) -> str:
    return (
        "rtk cargo run --release -p katana-ui-core-storybook --bin "
        f"katana-ui-core-storybook --locked -- --open-window {page}"
    )


def smoke_command_for(page: str) -> str:
    return (
        "rtk cargo run --release -p katana-ui-core-storybook --bin "
        f"katana-ui-core-storybook --locked -- --open-window 1 {page}"
    )


def write_evidence(root: Path, pages: tuple[str, ...] = ("text",)) -> Path:
    evidence = root / "evidence.json"
    evidence.write_text(
        json.dumps(
            [
                {
                    "page": page,
                    "command": command_for(page),
                    "smoke_command": smoke_command_for(page),
                    "minimum_observation_frames": 1,
                    "acceptance_observations": acceptance_observations_for(page),
                    "audit_evidence": [
                        evidence_item_for(page, check)
                        for check in acceptance_checks_for(page)
                    ],
                }
                for page in pages
            ]
        ),
        encoding="utf-8",
    )
    return evidence


def write_approval(root: Path, pages: tuple[str, ...] = ("text",)) -> Path:
    approval = root / "approval.json"
    approval.write_text(
        json.dumps(
            [
                {
                    "page": page,
                    "approved": True,
                    "approved_by": "user",
                    "approved_at": "2026-06-15T00:00:00+09:00",
                    "command": command_for(page),
                    "smoke_command": smoke_command_for(page),
                    "minimum_observation_frames": 1,
            "acceptance_checks": acceptance_checks_for(page),
            "acceptance_observations": acceptance_observations_for(page),
                    "acceptance_evidence_contract": text_evidence_contract()
                    if page == "text"
                    else [],
                    "manual_gate": "do not proceed to the next UI until this page is approved",
                }
                for page in pages
            ]
        ),
        encoding="utf-8",
    )
    return approval


def write_ledger(root: Path) -> Path:
    ledger = root / "ledger.md"
    ledger.write_text(
        "\n".join(
            [
                "| No | UI | 不足 | あるべき姿 | 設計/階層監査観点 | 現判定 |",
                "| ---: | --- | --- | --- | --- | --- |",
                "| 01 | text | Storybook ユーザー確認は未完了。 | ok | ok | manual_acceptance_pending |",
                "| 01a | text follow-up | Storybook ユーザー確認は未完了。 | ok | ok | manual_acceptance_pending |",
                "| 10 | checkbox | Storybook ユーザー確認は未完了。 | ok | ok | manual_acceptance_pending |",
                "| 10a | checkbox follow-up | detail | ok | ok | manual_acceptance_pending |",
                "| 04 | button | done | ok | ok | 実証済み |",
                "",
            ]
        ),
        encoding="utf-8",
    )
    return ledger
