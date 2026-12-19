from __future__ import annotations
import json
from pathlib import Path


def required_operations_for(page: str) -> list[str]:
    if page == "progress-bar":
        return ["pointer", "timed_tick"]
    return ["pointer", "keyboard"]


def manual_acceptance_order_for(page: str) -> int:
    if page == "progress-bar":
        return 30
    if page == "checkbox":
        return 20
    return 10


def dependency_layer_for(page: str) -> str:
    if page == "progress-bar":
        return "feedback-motion-meter"
    if page == "checkbox":
        return "binary-choice-state-display"
    return "foundation-text-selection"


def depends_on_for(page: str) -> list[str]:
    if page == "progress-bar":
        return ["text"]
    if page == "checkbox":
        return ["text"]
    return []


def minimum_observation_frames_for(page: str) -> int:
    if page == "progress-bar":
        return 48
    return 1


def command_for(page: str) -> str:
    return (
        "rtk cargo run --release -p katana-ui-core-storybook --bin "
        f"katana-ui-core-storybook --locked -- --open-window {page}"
    )


def smoke_command_for(page: str) -> str:
    return (
        "rtk cargo run --release -p katana-ui-core-storybook --bin "
        "katana-ui-core-storybook --locked -- --open-window "
        f"{minimum_observation_frames_for(page)} {page}"
    )


def acceptance_checks_for(page: str) -> list[str]:
    if page == "progress-bar":
        return [
            "progress_preview_click",
            "progress_timed_tick",
            "progress_timed_cycle",
            "progress_indeterminate_segment_motion",
        ]
    if page == "checkbox":
        return ["checkbox_pointer_checks_both_rows"]
    return [
        "text_drag_selection",
        "text_keyboard_copy",
        "text_keyboard_paste",
        "text_zero_distance_drag_no_selection",
    ]


def acceptance_observations_for(page: str) -> list[str]:
    if page == "progress-bar":
        return [
            "preview click advances meter from 65% to 82%",
            "meter advances from 65% to 82%",
            "meter cycles back to 0% after max",
            "indeterminate segment visibly moves on timed tick",
        ]
    if page == "checkbox":
        return ["Both rows toggle through core checkbox pointer events"]
    return [
        "Drag creates a visible text selection highlight",
        "Copy exports selected text",
        "Paste is ignored for display Text through the same keyboard clipboard contract",
        "Zero-distance drag does not create a selection action, highlight, or copy payload",
    ]


def write_manifest(root: Path, pages: tuple[str, ...] = ("progress-bar",)) -> Path:
    manifest = root / "manifest.json"
    manifest.write_text(
        json.dumps(
            {
                "ui": [
                    {
                        "page": page,
                        "audit_status": "partial",
                        "manual_acceptance_order": manual_acceptance_order_for(page),
                        "dependency_layer": dependency_layer_for(page),
                        "depends_on": depends_on_for(page),
                        "required_operations": required_operations_for(page),
                        "minimum_observation_frames": minimum_observation_frames_for(page),
                        "acceptance_checks": acceptance_checks_for(page),
                        "acceptance_observations": acceptance_observations_for(page),
                        "gaps": [
                            "manual_acceptance_pending: user confirmation is required"
                        ],
                    }
                    for page in pages
                ]
            }
        ),
        encoding="utf-8",
    )
    return manifest


def write_audit(root: Path, scenarios: list[dict[str, object]]) -> Path:
    audit = root / "audit.json"
    audit.write_text(json.dumps({"scenarios": scenarios}), encoding="utf-8")
    return audit


def progress_scenario(
    operation: str,
    state: str,
    body_pixel_diff: int,
) -> dict[str, object]:
    return {
        "page": "progress-bar",
        "operation": operation,
        "operation_kind": "timed_tick",
        "passed": True,
        "state": state,
        "action": "progress_tick",
        "event": "progress_changed",
        "body_pixel_diff": body_pixel_diff,
    }
