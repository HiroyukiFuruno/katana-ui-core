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
from .required_operations_for import progress_scenario, write_audit, write_manifest


class ReportsMissingManifestObservationFrameContractMethods:
    def test_reports_missing_manifest_observation_frame_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            payload = json.loads(manifest.read_text(encoding="utf-8"))
            payload["ui"][0].pop("minimum_observation_frames")
            manifest.write_text(json.dumps(payload), encoding="utf-8")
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

            with self.assertRaisesRegex(ValueError, "minimum_observation_frames"):
                manual_acceptance_smoke_failures(
                    manifest,
                    lambda _command: 0,
                    audit_path=audit,
                )

    def test_reports_progress_tick_audit_without_runtime_state(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            audit = write_audit(
                root,
                [
                    preview_click_scenario("percent=82", 120),
                    progress_scenario("progress_timed_tick", "percent=65", 120),
                    progress_scenario("progress_timed_cycle", "percent=0", 120),
                    progress_scenario(
                        "progress_indeterminate_segment_motion",
                        "percent=82",
                        120,
                    ),
                ],
            )

            failures = manual_acceptance_smoke_failures(
                manifest,
                lambda _command: 0,
                audit_path=audit,
            )

            self.assertEqual(
                ["progress-bar: progress_timed_tick must reach state percent=82"],
                failures,
            )

    def test_accepts_progress_bar_when_audit_proves_runtime_motion(self) -> None:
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

            failures = manual_acceptance_smoke_failures(
                manifest,
                lambda _command: 0,
                audit_path=audit,
            )

            self.assertEqual([], failures)

    def test_reports_text_selection_copy_wrong_operation_kind(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root, pages=("text",))
            drag = text_scenario("text_drag_selection", 4, 0)
            drag["operation_kind"] = "keyboard"
            copy = text_scenario("text_keyboard_copy", 0, 12)
            copy["operation_kind"] = "drag"
            zero = text_scenario("text_zero_distance_drag_no_selection", 0, 0)
            audit = write_audit(
                root,
                [
                    drag,
                    copy,
                    text_scenario("text_keyboard_paste", 0, 0),
                    zero,
                ],
            )

            failures = manual_acceptance_smoke_failures(
                manifest,
                lambda _command: 0,
                audit_path=audit,
            )

            self.assertEqual(
                [
                    "text: text_drag_selection must be a drag operation",
                    "text: text_keyboard_copy must be a keyboard operation",
                ],
                failures,
            )
