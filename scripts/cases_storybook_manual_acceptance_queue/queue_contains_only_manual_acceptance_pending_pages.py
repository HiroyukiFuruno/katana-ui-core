from __future__ import annotations
import json
import tempfile
from pathlib import Path
from storybook_manual_acceptance_queue import format_queue_entry, manual_acceptance_queue
from .pending_entry import pending_entry


class QueueContainsOnlyManualAcceptancePendingPagesMethods:
    def test_queue_contains_only_manual_acceptance_pending_pages(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = root / "manifest.json"
            manifest.write_text(
                json.dumps(
                    {
                        "ui": [
                            {
                                "page": "text",
                                "audit_status": "partial",
                                "manual_acceptance_order": 10,
                                "dependency_layer": "foundation-text",
                                "depends_on": [],
                                "required_operations": ["pointer", "drag", "keyboard"],
                                "acceptance_checks": [
                                    "text_drag_selection",
                                    "text_keyboard_copy",
                                    "text_zero_distance_drag_no_selection",
                                ],
                                "acceptance_observations": [
                                    "manifest text selection observation",
                                    "manifest clipboard copy observation",
                                    "manifest zero-distance drag no-op observation",
                                ],
                                "minimum_observation_frames": 1,
                                "gaps": [
                                    "manual_acceptance_pending: user confirmation is required"
                                ],
                            },
                            {
                                "page": "button",
                                "audit_status": "verified",
                                "required_operations": ["pointer"],
                                "gaps": [],
                            },
                            {
                                "page": "progress-bar",
                                "audit_status": "partial",
                                "manual_acceptance_order": 30,
                                "dependency_layer": "feedback-motion",
                                "depends_on": ["text"],
                                "required_operations": ["pointer", "timed_tick"],
                                "acceptance_checks": [
                                    "progress_preview_click",
                                    "progress_timed_tick",
                                    "progress_timed_cycle",
                                    "progress_indeterminate_segment_motion",
                                ],
                                "acceptance_observations": [
                                    "manifest progress preview click observation",
                                    "manifest progress tick observation",
                                    "manifest progress cycle observation",
                                    "manifest progress segment motion observation",
                                ],
                                "minimum_observation_frames": 96,
                                "gaps": [
                                    "manual_acceptance_pending: user confirmation is required"
                                ],
                            },
                        ]
                    }
                ),
                encoding="utf-8",
            )

            queue = manual_acceptance_queue(manifest)

            self.assertEqual(["text", "progress-bar"], [entry["page"] for entry in queue])
            self.assertEqual(10, queue[0]["manual_acceptance_order"])
            self.assertEqual("foundation-text", queue[0]["dependency_layer"])
            self.assertEqual([], queue[0]["depends_on"])
            self.assertEqual(["text"], queue[1]["depends_on"])
            self.assertEqual(
                "do not proceed to the next UI until this page is approved",
                queue[0]["manual_gate"],
            )
            self.assertEqual(
                "rtk cargo run --release -p katana-ui-core-storybook --bin "
                "katana-ui-core-storybook --locked -- --open-window text",
                queue[0]["command"],
            )
            self.assertEqual(
                "rtk cargo run --release -p katana-ui-core-storybook --bin "
                "katana-ui-core-storybook --locked -- --open-window 1 text",
                queue[0]["smoke_command"],
            )
            self.assertEqual(["pointer", "drag", "keyboard"], queue[0]["required_operations"])
            self.assertEqual(["pointer", "timed_tick"], queue[1]["required_operations"])
            self.assertEqual(96, queue[1]["minimum_observation_frames"])
            self.assertIn("progress_preview_click", queue[1]["acceptance_checks"])
            self.assertIn("progress_timed_cycle", queue[1]["acceptance_checks"])
            self.assertIn(
                "progress_indeterminate_segment_motion",
                queue[1]["acceptance_checks"],
            )
            self.assertIn(
                "manifest progress tick observation",
                queue[1]["acceptance_observations"],
            )
            self.assertIn(
                "manifest clipboard copy observation",
                queue[0]["acceptance_observations"],
            )
            self.assertEqual(
                "rtk cargo run --release -p katana-ui-core-storybook --bin "
                "katana-ui-core-storybook --locked -- --open-window 96 progress-bar",
                queue[1]["smoke_command"],
            )
            self.assertEqual(
                "progress-bar\toperations=pointer,timed_tick\t"
                "order=30\tlayer=feedback-motion\tdepends_on=text\t"
                "checks=progress_preview_click,progress_timed_tick,progress_timed_cycle,progress_indeterminate_segment_motion\t"
                "observe=manifest progress preview click observation;manifest progress tick observation;manifest progress cycle observation;manifest progress segment motion observation\t"
                "manual_gate=do not proceed to the next UI until this page is approved\t"
                "command=rtk cargo run --release -p katana-ui-core-storybook --bin "
                "katana-ui-core-storybook --locked -- --open-window progress-bar\t"
                "smoke=rtk cargo run --release -p katana-ui-core-storybook --bin "
                "katana-ui-core-storybook --locked -- --open-window 96 progress-bar",
                format_queue_entry(queue[1]),
            )

    def test_queue_sorts_by_manual_acceptance_order_not_manifest_position(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = root / "manifest.json"
            manifest.write_text(
                json.dumps(
                    {
                        "ui": [
                            pending_entry("checkbox", 20, "binary-choice", ["text"]),
                            pending_entry("text", 10, "foundation-text", []),
                        ]
                    }
                ),
                encoding="utf-8",
            )

            queue = manual_acceptance_queue(manifest)

            self.assertEqual(["text", "checkbox"], [entry["page"] for entry in queue])
