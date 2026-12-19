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


class ReportsUnexpectedEvidencePageBeforeApprovalMethods:
    def test_reports_unexpected_evidence_page_before_approval(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            evidence = root / "evidence.json"
            evidence.write_text(
                json.dumps(
                    [
                        {
                            "page": "button",
                            "command": command_for("button"),
                            "smoke_command": smoke_command_for("button"),
                            "minimum_observation_frames": 1,
                            "acceptance_observations": ["button click"],
                            "audit_evidence": [
                                {
                                    "check": "button_click",
                                    "passed": True,
                                }
                            ],
                        }
                    ]
                ),
                encoding="utf-8",
            )

            failures = manual_acceptance_evidence_report_failures(manifest, evidence)

            self.assertIn(
                "button: manual acceptance evidence has unexpected page",
                failures,
            )
            self.assertIn(
                "progress-bar: manual acceptance evidence report entry is missing",
                failures,
            )

    def test_reports_future_pending_evidence_page_before_current_approval(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root, pages=("text", "progress-bar"))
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
                            ],
                        },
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
                        },
                    ]
                ),
                encoding="utf-8",
            )

            failures = manual_acceptance_evidence_report_failures(
                manifest,
                evidence,
                pages={"text"},
            )

            self.assertIn(
                "progress-bar: manual acceptance evidence has future pending page",
                failures,
            )
