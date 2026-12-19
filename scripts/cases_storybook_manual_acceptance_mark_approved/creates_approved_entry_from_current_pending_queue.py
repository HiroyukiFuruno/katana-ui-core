from __future__ import annotations
import json
import tempfile
from pathlib import Path
from storybook_manual_acceptance_mark_approved import mark_manual_acceptance_approved
from .text_evidence_contract import text_evidence_contract, write_manifest


class CreatesApprovedEntryFromCurrentPendingQueueMethods:
    def test_creates_approved_entry_from_current_pending_queue(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            approval_log = root / "approval.json"

            output = mark_manual_acceptance_approved(
                manifest,
                approval_log,
                {"text"},
                "hiroyuki",
                "2026-06-15T12:00:00+09:00",
            )

            entries = json.loads(approval_log.read_text(encoding="utf-8"))
            self.assertEqual(["text"], [entry["page"] for entry in entries])
            text = entries[0]
            self.assertIs(text["approved"], True)
            self.assertEqual("hiroyuki", text["approved_by"])
            self.assertEqual("2026-06-15T12:00:00+09:00", text["approved_at"])
            self.assertIn("--open-window text", text["command"])
            self.assertIn("--open-window 1 text", text["smoke_command"])
            self.assertEqual(1, text["minimum_observation_frames"])
            self.assertEqual(
                [
                    "text_drag_selection",
                    "text_keyboard_copy",
                    "text_zero_distance_drag_no_selection",
                ],
                text["acceptance_checks"],
            )
            self.assertEqual(
                ["drag text", "copy text", "zero distance drag no-op"],
                text["acceptance_observations"],
            )
            self.assertEqual(text_evidence_contract(), text["acceptance_evidence_contract"])
            self.assertEqual(
                "do not proceed to the next UI until this page is approved",
                text["manual_gate"],
            )
            self.assertEqual(["text: marked approved"], output)

    def test_rejects_existing_future_pending_approval_before_writing_log(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            approval_log = root / "approval.json"
            approval_log.write_text(
                json.dumps(
                    [
                        {
                            "page": "checkbox",
                            "approved": True,
                            "approved_by": "user",
                            "approved_at": "2026-06-15T11:00:00+09:00",
                        },
                        {
                            "page": "text",
                            "approved": False,
                            "command": "stale",
                        },
                    ]
                ),
                encoding="utf-8",
            )

            before = approval_log.read_text(encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "checkbox: approval log has future pending page"):
                mark_manual_acceptance_approved(
                    manifest,
                    approval_log,
                    {"text"},
                    "hiroyuki",
                    "2026-06-15T12:00:00+09:00",
                )
            self.assertEqual(before, approval_log.read_text(encoding="utf-8"))

    def test_rejects_existing_approval_log_with_duplicate_page(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            approval_log = root / "approval.json"
            approval_log.write_text(
                json.dumps(
                    [
                        {"page": "text", "approved": True},
                        {"page": "text", "approved": True},
                    ]
                ),
                encoding="utf-8",
            )

            with self.assertRaisesRegex(ValueError, "text: approval log entry is duplicated"):
                mark_manual_acceptance_approved(
                    manifest,
                    approval_log,
                    {"text"},
                    "hiroyuki",
                    "2026-06-15T12:00:00+09:00",
                )

    def test_rejects_existing_approval_log_with_unexpected_page(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            approval_log = root / "approval.json"
            approval_log.write_text(
                json.dumps([{"page": "button", "approved": True}]),
                encoding="utf-8",
            )

            with self.assertRaisesRegex(ValueError, "button: approval log has unexpected page"):
                mark_manual_acceptance_approved(
                    manifest,
                    approval_log,
                    {"text"},
                    "hiroyuki",
                    "2026-06-15T12:00:00+09:00",
                )

    def test_rejects_non_pending_page(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)

            with self.assertRaisesRegex(ValueError, "button"):
                mark_manual_acceptance_approved(
                    manifest,
                    root / "approval.json",
                    {"button"},
                    "hiroyuki",
                    "2026-06-15T12:00:00+09:00",
                )
