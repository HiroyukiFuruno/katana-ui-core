from __future__ import annotations
import json
from pathlib import Path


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
                        "gaps": ["manual_acceptance_pending: text pending"],
                    },
                ]
            }
        ),
        encoding="utf-8",
    )
    return manifest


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
                "",
            ]
        ),
        encoding="utf-8",
    )
    return ledger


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


def write_evidence(root: Path) -> Path:
    evidence = root / "evidence.json"
    evidence.write_text(
        json.dumps(
            [
                {
                    "page": "text",
                    "command": command_for("text"),
                    "smoke_command": smoke_command_for("text"),
                    "minimum_observation_frames": 1,
                    "acceptance_observations": [
                        "drag text",
                        "copy text",
                        "zero distance drag no-op",
                    ],
                    "audit_evidence": [
                        {
                            "check": "text_drag_selection",
                            "passed": True,
                            "operation_kind": "drag",
                            "state": "selection=active",
                            "action": "select_text",
                            "event": "text_selection_changed",
                            "body_pixel_diff": 12,
                        },
                        {
                            "check": "text_keyboard_copy",
                            "passed": True,
                            "operation_kind": "keyboard",
                            "state": "clipboard=selected_text",
                            "action": "copy_selection",
                            "event": "clipboard_copy",
                            "clipboard_text_len": 8,
                        },
                        {
                            "check": "text_zero_distance_drag_no_selection",
                            "passed": True,
                            "operation_kind": "drag",
                            "state": "idle",
                            "body_pixel_diff": 0,
                            "clipboard_text_len": 0,
                            "action": "none",
                            "event": "none",
                        }
                    ],
                }
            ]
        ),
        encoding="utf-8",
    )
    return evidence
