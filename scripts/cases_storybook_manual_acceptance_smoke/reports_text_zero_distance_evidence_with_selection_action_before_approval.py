from __future__ import annotations
import json
import tempfile
from pathlib import Path
from storybook_manual_acceptance_smoke import (
    manual_acceptance_evidence_report,
    manual_acceptance_evidence_report_failures,
    manual_acceptance_smoke_failures,
)
from .preview_click_scenario import text_scenario
from .required_operations_for import (
    acceptance_observations_for,
    command_for,
    minimum_observation_frames_for,
    smoke_command_for,
    write_audit,
    write_manifest,
)


class ReportsTextZeroDistanceEvidenceWithSelectionActionBeforeApprovalMethods:
    def test_reports_text_zero_distance_evidence_with_selection_action_before_approval(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root, pages=("text",))
            evidence = root / "evidence.json"
            evidence.write_text(
                json.dumps(
                    [
                        {
                            "page": "text",
                            "command": command_for("text"),
                            "smoke_command": smoke_command_for("text"),
                            "minimum_observation_frames": minimum_observation_frames_for(
                                "text"
                            ),
                            "acceptance_observations": acceptance_observations_for("text"),
                            "audit_evidence": [
                                text_scenario("text_drag_selection", 12, 0)
                                | {"check": "text_drag_selection"},
                                text_scenario("text_keyboard_copy", 0, 8)
                                | {"check": "text_keyboard_copy"},
                                text_scenario(
                                    "text_zero_distance_drag_no_selection",
                                    0,
                                    0,
                                )
                                | {
                                    "check": "text_zero_distance_drag_no_selection",
                                    "state": "selecting",
                                    "action": "select_text",
                                    "event": "text_selection_changed",
                                },
                            ],
                        }
                    ]
                ),
                encoding="utf-8",
            )

            failures = manual_acceptance_evidence_report_failures(manifest, evidence)

            self.assertIn(
                "text: manual acceptance evidence text_zero_distance_drag_no_selection must include action none",
                failures,
            )
            self.assertIn(
                "text: manual acceptance evidence text_zero_distance_drag_no_selection must include event none",
                failures,
            )
            self.assertIn(
                "text: manual acceptance evidence text_zero_distance_drag_no_selection must include state idle",
                failures,
            )

    def test_reports_checkbox_live_audit_missing_pointer_payload(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root, pages=("checkbox",))
            audit = write_audit(
                root,
                [
                    {
                        "page": "checkbox",
                        "operation": "checkbox_pointer_checks_both_rows",
                        "passed": True,
                    }
                ],
            )

            failures = manual_acceptance_smoke_failures(
                manifest,
                lambda _command: 0,
                audit_path=audit,
            )

            self.assertIn(
                "checkbox: checkbox_pointer_checks_both_rows must be a pointer operation",
                failures,
            )
            self.assertIn(
                "checkbox: checkbox_pointer_checks_both_rows must use action checkbox_toggle",
                failures,
            )
            self.assertIn(
                "checkbox: checkbox_pointer_checks_both_rows must emit event checked_changed",
                failures,
            )
            self.assertIn(
                "checkbox: checkbox_pointer_checks_both_rows must change rendered checkbox pixels",
                failures,
            )

    def test_reports_text_live_audit_zero_distance_drag_payload(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root, pages=("text",))
            audit = write_audit(
                root,
                [
                    text_scenario("text_drag_selection", 12, 0),
                    text_scenario("text_keyboard_copy", 0, 8),
                    {
                        "page": "text",
                        "operation": "text_zero_distance_drag_no_selection",
                        "operation_kind": "drag",
                        "passed": True,
                        "state": "selecting",
                        "action": "select_text",
                        "event": "text_selection_changed",
                        "body_pixel_diff": 2,
                        "clipboard_text_len": 1,
                    },
                ],
            )

            failures = manual_acceptance_smoke_failures(
                manifest,
                lambda _command: 0,
                audit_path=audit,
            )

            self.assertIn(
                "text: text_zero_distance_drag_no_selection must not change rendered selection pixels",
                failures,
            )
            self.assertIn(
                "text: text_zero_distance_drag_no_selection must not copy text to clipboard",
                failures,
            )
            self.assertIn(
                "text: text_zero_distance_drag_no_selection must not emit a selection action",
                failures,
            )
            self.assertIn(
                "text: text_zero_distance_drag_no_selection must not emit a selection event",
                failures,
            )
            self.assertIn(
                "text: text_zero_distance_drag_no_selection must remain state idle",
                failures,
            )
