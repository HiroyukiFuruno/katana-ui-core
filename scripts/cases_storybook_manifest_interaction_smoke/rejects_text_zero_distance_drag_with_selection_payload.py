from __future__ import annotations
import tempfile
from pathlib import Path
from storybook_manifest_interaction_smoke import manifest_smoke_failures
from .fixture import write_fixture


class RejectsTextZeroDistanceDragWithSelectionPayloadMethods:
    def test_rejects_text_zero_distance_drag_with_selection_payload(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, audit = write_fixture(
                root,
                status="verified",
                page="text",
                declared_operations=("pointer", "keyboard", "drag", "timed_tick"),
                required_operations=("drag", "keyboard"),
                audit_operations=("drag", "keyboard"),
                keyboard_operation="text_keyboard_copy",
                zero_distance_action="select_text",
                zero_distance_event="text_selection_changed",
                zero_distance_body_pixel_diff=2,
                zero_distance_clipboard_text_len=1,
            )

            failures = manifest_smoke_failures(manifest, audit)

            self.assertIn(
                "text: zero-distance drag must not select, repaint selection, or copy payload",
                failures,
            )

    def test_rejects_progress_bar_timed_tick_without_progress_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, audit = write_fixture(
                root,
                status="verified",
                page="progress-bar",
                required_operations=("pointer", "timed_tick"),
                audit_operations=("pointer", "timed_tick"),
                timed_tick_action="none",
                timed_tick_event="none",
                timed_tick_state="idle",
            )

            failures = manifest_smoke_failures(manifest, audit)

            self.assertIn(
                "progress-bar: timed_tick must pass progress_tick/progress_changed with percent=82 and repaint",
                failures,
            )

    def test_rejects_progress_bar_pointer_without_progress_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, audit = write_fixture(
                root,
                status="verified",
                page="progress-bar",
                required_operations=("pointer", "timed_tick"),
                audit_operations=("pointer", "timed_tick"),
                pointer_action="none",
                pointer_event="none",
                pointer_state="idle",
            )

            failures = manifest_smoke_failures(manifest, audit)

            self.assertIn(
                "progress-bar: pointer preview click must pass progress_change/progress_changed with percent=82 and repaint",
                failures,
            )

    def test_rejects_progress_bar_timed_tick_that_does_not_advance_percent(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, audit = write_fixture(
                root,
                status="verified",
                page="progress-bar",
                required_operations=("pointer", "timed_tick"),
                audit_operations=("pointer", "timed_tick"),
                timed_tick_state="percent=65",
            )

            failures = manifest_smoke_failures(manifest, audit)

            self.assertIn(
                "progress-bar: timed_tick must pass progress_tick/progress_changed with percent=82 and repaint",
                failures,
            )

    def test_rejects_progress_bar_without_timed_cycle_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, audit = write_fixture(
                root,
                status="verified",
                page="progress-bar",
                required_operations=("pointer", "timed_tick"),
                audit_operations=("pointer", "timed_tick"),
                include_timed_cycle=False,
            )

            failures = manifest_smoke_failures(manifest, audit)

            self.assertIn(
                "progress-bar: timed_tick must include progress_timed_cycle to percent=0 with repaint",
                failures,
            )

    def test_rejects_progress_bar_without_indeterminate_motion_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, audit = write_fixture(
                root,
                status="verified",
                page="progress-bar",
                required_operations=("pointer", "timed_tick"),
                audit_operations=("pointer", "timed_tick"),
                include_indeterminate_motion=False,
            )

            failures = manifest_smoke_failures(manifest, audit)

            self.assertIn(
                "progress-bar: timed_tick must include indeterminate segment motion with repaint",
                failures,
            )
