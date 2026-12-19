from __future__ import annotations
import json
from pathlib import Path
from .blocked_manifest import command_for, smoke_command_for


def text_evidence_contract() -> list[dict[str, str]]:
    return [
        {
            "check": "text_drag_selection",
            "operation_kind": "drag",
            "state": "selection=active",
            "action": "select_text",
            "event": "text_selection_changed",
        },
        {
            "check": "text_keyboard_copy",
            "operation_kind": "keyboard",
            "state": "clipboard=selected_text",
            "action": "copy_selection",
            "event": "clipboard_copy",
        },
        {
            "check": "text_zero_distance_drag_no_selection",
            "operation_kind": "drag",
            "state": "idle",
            "action": "none",
            "event": "none",
        },
    ]


def write_manifest(root: Path) -> Path:
    manifest = root / "manifest.json"
    manifest.write_text(
        json.dumps(
            {
                "ui": [
                    {
                        "page": "checkbox",
                        "audit_status": "partial",
                        "manual_acceptance_order": 20,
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
                        "manual_acceptance_order": 10,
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


def write_approved_log(root: Path) -> Path:
    approval = root / "approval.json"
    approval.write_text(
        json.dumps(
            [
                {
                    "page": "text",
                    "approved": True,
                    "approved_by": "hiroyuki",
                    "approved_at": "2026-06-15T12:00:00+09:00",
                    "command": command_for("text"),
                    "smoke_command": smoke_command_for("text"),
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
                    "manual_gate": "do not proceed to the next UI until this page is approved",
                }
            ]
        ),
        encoding="utf-8",
    )
    return approval


def write_unapproved_log(root: Path) -> Path:
    approval = write_approved_log(root)
    payload = json.loads(approval.read_text(encoding="utf-8"))
    payload[0]["approved"] = False
    payload[0]["approved_by"] = ""
    approval.write_text(json.dumps(payload), encoding="utf-8")
    return approval
