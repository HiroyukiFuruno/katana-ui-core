from __future__ import annotations
import json
import tempfile
from pathlib import Path
from storybook_manual_acceptance_smoke import (
    manual_acceptance_evidence_report,
    manual_acceptance_evidence_report_failures,
    manual_acceptance_smoke_failures,
)
from .preview_click_scenario import preview_click_scenario, text_scenario
from .required_operations_for import acceptance_observations_for, progress_scenario, write_audit, write_manifest


class EvidenceReportCanBeFilteredToSmokedPageMethods:
    def test_evidence_report_can_be_filtered_to_smoked_page(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root, pages=("text", "progress-bar"))
            audit = write_audit(
                root,
                [
                    text_scenario("text_drag_selection", 4, 0),
                    text_scenario("text_keyboard_copy", 0, 12),
                    preview_click_scenario("percent=82", 120),
                    progress_scenario("progress_timed_tick", "percent=82", 120),
                    progress_scenario("progress_timed_cycle", "percent=0", 120),
                    progress_scenario(
                        "progress_indeterminate_segment_motion",
                        "percent=82",
                        120,
                    ),
                ],
            )

            report = manual_acceptance_evidence_report(
                manifest,
                audit,
                pages={"progress-bar"},
            )

            self.assertEqual(["progress-bar"], [entry["page"] for entry in report])

    def test_evidence_report_copies_text_zero_distance_action_event_payload(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root, pages=("text",))
            audit = write_audit(
                root,
                [
                    text_scenario("text_drag_selection", 4, 0),
                    text_scenario("text_keyboard_copy", 0, 12),
                    text_scenario("text_zero_distance_drag_no_selection", 0, 0),
                ],
            )

            report = manual_acceptance_evidence_report(manifest, audit)

            zero = next(
                item
                for item in report[0]["audit_evidence"]
                if item["check"] == "text_zero_distance_drag_no_selection"
            )
            self.assertEqual("drag", zero["operation_kind"])
            self.assertEqual("none", zero["action"])
            self.assertEqual("none", zero["event"])
            self.assertEqual(0, zero["body_pixel_diff"])
            self.assertEqual(0, zero["clipboard_text_len"])

    def test_reports_evidence_file_missing_manual_queue_page(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root, pages=("text", "progress-bar"))
            evidence = root / "evidence.json"
            evidence.write_text(
                json.dumps(
                    [
                        {
                            "page": "progress-bar",
                            "command": "wrong",
                            "smoke_command": "wrong",
                            "minimum_observation_frames": 1,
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
                        }
                    ]
                ),
                encoding="utf-8",
            )

            failures = manual_acceptance_evidence_report_failures(manifest, evidence)

            self.assertIn(
                "text: manual acceptance evidence report entry is missing",
                failures,
            )
            self.assertIn(
                "progress-bar: manual acceptance evidence command does not match queue",
                failures,
            )
            self.assertIn(
                "progress-bar: manual acceptance evidence smoke_command does not match queue",
                failures,
            )
            self.assertIn(
                "progress-bar: manual acceptance evidence minimum_observation_frames does not match queue",
                failures,
            )
