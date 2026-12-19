from __future__ import annotations
import json
import tempfile
from pathlib import Path
from storybook_manual_acceptance_smoke import (
    manual_acceptance_evidence_report,
    manual_acceptance_evidence_report_failures,
    manual_acceptance_smoke_failures,
)
from .required_operations_for import (
    acceptance_observations_for,
    command_for,
    minimum_observation_frames_for,
    smoke_command_for,
    write_manifest,
)


class ReportsDuplicateEvidenceChecksBeforeApprovalMethods:
    def test_reports_duplicate_evidence_checks_before_approval(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            evidence = root / "evidence.json"
            evidence.write_text(
                json.dumps(
                    [
                        {
                            "page": "progress-bar",
                            "command": command_for("progress-bar"),
                            "smoke_command": smoke_command_for("progress-bar"),
                            "minimum_observation_frames": minimum_observation_frames_for(
                                "progress-bar"
                            ),
                            "acceptance_observations": acceptance_observations_for(
                                "progress-bar"
                            ),
                            "audit_evidence": [
                                {
                                    "check": "progress_preview_click",
                                    "passed": True,
                                },
                                {
                                    "check": "progress_preview_click",
                                    "passed": True,
                                },
                                {
                                    "check": "progress_timed_tick",
                                    "passed": True,
                                },
                                {
                                    "check": "progress_timed_cycle",
                                    "passed": True,
                                },
                                {
                                    "check": "progress_indeterminate_segment_motion",
                                    "passed": True,
                                },
                            ],
                        }
                    ]
                ),
                encoding="utf-8",
            )

            failures = manual_acceptance_evidence_report_failures(manifest, evidence)

            self.assertIn(
                "progress-bar: manual acceptance evidence check progress_preview_click is duplicated",
                failures,
            )

    def test_reports_text_evidence_missing_operation_kind_and_payload_before_approval(self) -> None:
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
                                {
                                    "check": "text_drag_selection",
                                    "passed": True,
                                },
                                {
                                    "check": "text_keyboard_copy",
                                    "passed": True,
                                },
                                {
                                    "check": "text_zero_distance_drag_no_selection",
                                    "passed": True,
                                },
                            ],
                        }
                    ]
                ),
                encoding="utf-8",
            )

            failures = manual_acceptance_evidence_report_failures(manifest, evidence)

            self.assertIn(
                "text: manual acceptance evidence text_drag_selection must include operation_kind drag",
                failures,
            )
            self.assertIn(
                "text: manual acceptance evidence text_drag_selection must include positive body_pixel_diff",
                failures,
            )
            self.assertIn(
                "text: manual acceptance evidence text_drag_selection must include action select_text",
                failures,
            )
            self.assertIn(
                "text: manual acceptance evidence text_drag_selection must include event text_selection_changed",
                failures,
            )
            self.assertIn(
                "text: manual acceptance evidence text_drag_selection must include state selection=active",
                failures,
            )
            self.assertIn(
                "text: manual acceptance evidence text_keyboard_copy must include operation_kind keyboard",
                failures,
            )
            self.assertIn(
                "text: manual acceptance evidence text_keyboard_copy must include positive clipboard_text_len",
                failures,
            )
            self.assertIn(
                "text: manual acceptance evidence text_keyboard_copy must include action copy_selection",
                failures,
            )
            self.assertIn(
                "text: manual acceptance evidence text_keyboard_copy must include event clipboard_copy",
                failures,
            )
            self.assertIn(
                "text: manual acceptance evidence text_keyboard_copy must include state clipboard=selected_text",
                failures,
            )
            self.assertIn(
                "text: manual acceptance evidence text_zero_distance_drag_no_selection must include operation_kind drag",
                failures,
            )
