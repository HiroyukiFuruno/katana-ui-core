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
    write_manifest,
)


class ReportsEvidenceFileMissingExpectedCheckMethods:
    def test_reports_evidence_file_missing_expected_check(self) -> None:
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
                                    "check": "progress_timed_tick",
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
                "progress-bar: manual acceptance evidence missing check progress_timed_cycle",
                failures,
            )

    def test_reports_evidence_file_with_unexpected_check(self) -> None:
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
                                | {"check": "text_zero_distance_drag_no_selection"},
                                {
                                    "check": "text_stale_extra_check",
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
                "text: manual acceptance evidence has unexpected check text_stale_extra_check",
                failures,
            )

    def test_reports_duplicate_evidence_pages_before_approval(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            evidence = root / "evidence.json"
            valid_entry = {
                "page": "progress-bar",
                "command": command_for("progress-bar"),
                "smoke_command": smoke_command_for("progress-bar"),
                "minimum_observation_frames": minimum_observation_frames_for(
                    "progress-bar"
                ),
                "acceptance_observations": acceptance_observations_for("progress-bar"),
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
            }
            evidence.write_text(json.dumps([valid_entry, valid_entry]), encoding="utf-8")

            failures = manual_acceptance_evidence_report_failures(manifest, evidence)

            self.assertIn(
                "progress-bar: manual acceptance evidence report entry is duplicated",
                failures,
            )
