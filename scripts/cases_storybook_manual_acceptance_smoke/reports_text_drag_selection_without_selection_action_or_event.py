from __future__ import annotations
import tempfile
from pathlib import Path
from storybook_manual_acceptance_smoke import (
    manual_acceptance_evidence_report,
    manual_acceptance_evidence_report_failures,
    manual_acceptance_smoke_failures,
)
from .preview_click_scenario import preview_click_scenario, text_scenario
from .required_operations_for import progress_scenario, write_audit, write_manifest


class ReportsTextDragSelectionWithoutSelectionActionOrEventMethods:
    def test_reports_text_drag_selection_without_selection_action_or_event(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root, pages=("text",))
            drag = text_scenario("text_drag_selection", 4, 0)
            drag["action"] = "none"
            drag["event"] = "none"
            audit = write_audit(
                root,
                [
                    drag,
                    text_scenario("text_keyboard_copy", 0, 12),
                    text_scenario("text_zero_distance_drag_no_selection", 0, 0),
                ],
            )

            failures = manual_acceptance_smoke_failures(
                manifest,
                lambda _command: 0,
                audit_path=audit,
            )

            self.assertIn(
                "text: text_drag_selection must emit action select_text",
                failures,
            )
            self.assertIn(
                "text: text_drag_selection must emit event text_selection_changed",
                failures,
            )

    def test_reports_text_keyboard_copy_without_copy_action_or_event(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root, pages=("text",))
            copy = text_scenario("text_keyboard_copy", 0, 12)
            copy["action"] = "none"
            copy["event"] = "none"
            audit = write_audit(
                root,
                [
                    text_scenario("text_drag_selection", 4, 0),
                    copy,
                    text_scenario("text_zero_distance_drag_no_selection", 0, 0),
                ],
            )

            failures = manual_acceptance_smoke_failures(
                manifest,
                lambda _command: 0,
                audit_path=audit,
            )

            self.assertIn(
                "text: text_keyboard_copy must emit action copy_selection",
                failures,
            )
            self.assertIn(
                "text: text_keyboard_copy must emit event clipboard_copy",
                failures,
            )

    def test_builds_observation_evidence_report_from_manifest_and_audit(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            audit = write_audit(
                root,
                [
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

            report = manual_acceptance_evidence_report(manifest, audit)

            self.assertEqual("progress-bar", report[0]["page"])
            self.assertEqual(
                "rtk cargo run --release -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- --open-window progress-bar",
                report[0]["command"],
            )
            self.assertEqual(
                "rtk cargo run --release -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- --open-window 48 progress-bar",
                report[0]["smoke_command"],
            )
            self.assertEqual(48, report[0]["minimum_observation_frames"])
            self.assertEqual(
                [
                    "preview click advances meter from 65% to 82%",
                    "meter advances from 65% to 82%",
                    "meter cycles back to 0% after max",
                    "indeterminate segment visibly moves on timed tick",
                ],
                report[0]["acceptance_observations"],
            )
            self.assertEqual(
                [
                    {
                        "check": "progress_preview_click",
                        "passed": True,
                        "operation_kind": "pointer",
                        "state": "percent=82",
                        "action": "progress_change",
                        "event": "progress_changed",
                        "body_pixel_diff": 120,
                    },
                    {
                        "check": "progress_timed_tick",
                        "passed": True,
                        "operation_kind": "timed_tick",
                        "state": "percent=82",
                        "action": "progress_tick",
                        "event": "progress_changed",
                        "body_pixel_diff": 120,
                    },
                    {
                        "check": "progress_timed_cycle",
                        "passed": True,
                        "operation_kind": "timed_tick",
                        "state": "percent=0",
                        "action": "progress_tick",
                        "event": "progress_changed",
                        "body_pixel_diff": 120,
                    },
                    {
                        "check": "progress_indeterminate_segment_motion",
                        "passed": True,
                        "operation_kind": "timed_tick",
                        "state": "percent=82",
                        "action": "progress_tick",
                        "event": "progress_changed",
                        "body_pixel_diff": 120,
                    },
                ],
                report[0]["audit_evidence"],
            )
