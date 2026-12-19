from __future__ import annotations
import tempfile
from pathlib import Path
from storybook_manual_acceptance_mark_approved import mark_manual_acceptance_approved
from .text_evidence_contract import write_blocked_manifest, write_manifest


class RejectsOutOfOrderPageMethods:
    def test_rejects_out_of_order_page(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)

            with self.assertRaisesRegex(ValueError, "next pending page is text"):
                mark_manual_acceptance_approved(
                    manifest,
                    root / "approval.json",
                    {"checkbox"},
                    "hiroyuki",
                    "2026-06-15T12:00:00+09:00",
                )

    def test_rejects_next_page_with_pending_dependency_before_writing_log(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_blocked_manifest(root)
            approval_log = root / "approval.json"

            with self.assertRaisesRegex(ValueError, "checkbox depends on pending pages: text"):
                mark_manual_acceptance_approved(
                    manifest,
                    approval_log,
                    {"checkbox"},
                    "hiroyuki",
                    "2026-06-15T12:00:00+09:00",
                )

            self.assertFalse(approval_log.exists())

    def test_rejects_multiple_pages_at_once(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)

            with self.assertRaisesRegex(ValueError, "one page at a time"):
                mark_manual_acceptance_approved(
                    manifest,
                    root / "approval.json",
                    {"text", "checkbox"},
                    "hiroyuki",
                    "2026-06-15T12:00:00+09:00",
                )

    def test_rejects_missing_approval_metadata(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)

            with self.assertRaisesRegex(ValueError, "approved_by"):
                mark_manual_acceptance_approved(
                    manifest,
                    root / "approval.json",
                    {"checkbox"},
                    "",
                    "2026-06-15T12:00:00+09:00",
                )
            with self.assertRaisesRegex(ValueError, "approved_at"):
                mark_manual_acceptance_approved(
                    manifest,
                    root / "approval.json",
                    {"checkbox"},
                    "hiroyuki",
                    "",
                )

    def test_rejects_non_iso_or_timezone_less_approved_at(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)

            for approved_at in ["today", "2026-06-15T12:00:00"]:
                with self.subTest(approved_at=approved_at):
                    with self.assertRaisesRegex(ValueError, "approved_at"):
                        mark_manual_acceptance_approved(
                            manifest,
                            root / "approval.json",
                            {"text"},
                            "hiroyuki",
                            approved_at,
                        )

    def test_dry_run_does_not_write_log(self) -> None:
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
                dry_run=True,
            )

            self.assertFalse(approval_log.exists())
            self.assertIn("dry-run: no files changed", output)
