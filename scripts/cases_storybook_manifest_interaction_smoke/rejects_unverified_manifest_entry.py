from __future__ import annotations
import tempfile
from pathlib import Path
from storybook_manifest_interaction_smoke import manifest_smoke_failures
from .fixture import write_fixture


class RejectsUnverifiedManifestEntryMethods:
    def test_rejects_unverified_manifest_entry(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, audit = write_fixture(root, status="unverified")

            failures = manifest_smoke_failures(manifest, audit)

            self.assertIn(
                "button: audit_status must be verified before interaction smoke passes",
                failures,
            )

    def test_accepts_verified_manifest_entry_with_live_audit(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, audit = write_fixture(root, status="verified")

            self.assertEqual([], manifest_smoke_failures(manifest, audit))

    def test_accepts_manual_acceptance_pending_when_live_contract_is_covered(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, audit = write_fixture(
                root,
                status="partial",
                gaps=("manual_acceptance_pending: user confirmation is required",),
            )

            self.assertEqual([], manifest_smoke_failures(manifest, audit))

    def test_rejects_missing_required_operation_evidence(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, audit = write_fixture(
                root,
                status="verified",
                required_operations=("pointer", "keyboard"),
                audit_operations=("pointer",),
            )

            failures = manifest_smoke_failures(manifest, audit)

            self.assertIn(
                "button: live interaction audit missing required operation(s): keyboard",
                failures,
            )

    def test_rejects_manifest_acceptance_check_missing_from_live_audit(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, audit = write_fixture(
                root,
                status="verified",
                acceptance_checks=("button_keyboard_activation",),
            )

            failures = manifest_smoke_failures(manifest, audit)

            self.assertIn(
                "button: live interaction audit missing acceptance check(s): button_keyboard_activation",
                failures,
            )

    def test_rejects_required_operation_missing_from_declared_operation_kinds(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, audit = write_fixture(
                root,
                status="verified",
                declared_operations=("pointer",),
                required_operations=("pointer", "timed_tick"),
                audit_operations=("pointer", "timed_tick"),
            )

            failures = manifest_smoke_failures(manifest, audit)

            self.assertIn(
                "button: required operation is not declared in operation_kinds: timed_tick",
                failures,
            )

    def test_rejects_text_keyboard_copy_without_clipboard_payload(self) -> None:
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
                keyboard_clipboard_text_len=0,
            )

            failures = manifest_smoke_failures(manifest, audit)

            self.assertIn(
                "text: keyboard copy must produce clipboard payload through copy_selection/clipboard_copy",
                failures,
            )

    def test_rejects_text_keyboard_copy_without_action_event_contract(self) -> None:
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
                keyboard_action="none",
                keyboard_event="none",
                keyboard_clipboard_text_len=12,
            )

            failures = manifest_smoke_failures(manifest, audit)

            self.assertIn(
                "text: keyboard copy must produce clipboard payload through copy_selection/clipboard_copy",
                failures,
            )
