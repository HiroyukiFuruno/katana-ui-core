from __future__ import annotations
import json
from pathlib import Path


def evidence_item_for(page: str, check: str) -> dict[str, object]:
    item: dict[str, object] = {
        "check": check,
        "passed": True,
    }
    if page == "text" and check == "text_drag_selection":
        item["operation_kind"] = "drag"
        item["state"] = "selection=active"
        item["action"] = "select_text"
        item["event"] = "text_selection_changed"
        item["body_pixel_diff"] = 12
    if page == "text" and check == "text_keyboard_copy":
        item["operation_kind"] = "keyboard"
        item["state"] = "clipboard=selected_text"
        item["action"] = "copy_selection"
        item["event"] = "clipboard_copy"
        item["clipboard_text_len"] = 8
    if page == "text" and check == "text_zero_distance_drag_no_selection":
        item["operation_kind"] = "drag"
        item["state"] = "idle"
        item["body_pixel_diff"] = 0
        item["clipboard_text_len"] = 0
        item["action"] = "none"
        item["event"] = "none"
    if page == "checkbox":
        item["operation_kind"] = "pointer"
        item["action"] = "checkbox_toggle"
        item["event"] = "checked_changed"
        item["body_pixel_diff"] = 12
    return item


def acceptance_checks_for(page: str) -> list[str]:
    if page == "checkbox":
        return ["checkbox_pointer_checks_both_rows"]
    return [
        "text_drag_selection",
        "text_keyboard_copy",
        "text_zero_distance_drag_no_selection",
    ]


def acceptance_observations_for(page: str) -> list[str]:
    if page == "checkbox":
        return ["both checked"]
    return [
        "drag text",
        "copy text",
        "zero distance drag no-op",
    ]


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
    return ["drag text", "copy text", "zero distance drag no-op"]


def write_manifest(root: Path) -> Path:
    manifest = root / "manifest.json"
    manifest.write_text(
        json.dumps(
            {
                "ui": [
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
                        "page": "button",
                        "audit_status": "verified",
                        "gaps": [],
                    },
                ]
            }
        ),
        encoding="utf-8",
    )
    return manifest
