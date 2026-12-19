from __future__ import annotations
import json
import tempfile
from pathlib import Path
from storybook_manual_acceptance_complete_next import complete_next_manual_acceptance
from .blocked_manifest import write_blocked_manifest, write_evidence, write_ledger
from .text_evidence_contract import write_approved_log, write_manifest


class RejectsWithoutLedgerPendingBeforeWritingApprovalLogMethods:
    def test_rejects_without_ledger_pending_before_writing_approval_log(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            ledger = root / "ledger.md"
            ledger.write_text(
                "| No | UI | 不足 | あるべき姿 | 設計/階層監査観点 | 現判定 |\n"
                "| ---: | --- | --- | --- | --- | --- |\n"
                "| 10 | checkbox | pending | ok | ok | manual_acceptance_pending |\n",
                encoding="utf-8",
            )
            evidence = write_evidence(root)
            approval = write_approved_log(root)

            with self.assertRaisesRegex(ValueError, "ledger row"):
                complete_next_manual_acceptance(
                    manifest,
                    ledger,
                    evidence,
                    approval,
                    "hiroyuki",
                    "2026-06-15T12:00:00+09:00",
                )

            manifest_payload = json.loads(manifest.read_text(encoding="utf-8"))
            text = next(entry for entry in manifest_payload["ui"] if entry["page"] == "text")
            self.assertEqual("partial", text["audit_status"])

    def test_rejects_when_only_follow_up_ledger_row_is_pending_before_writing_approval_log(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            ledger = root / "ledger.md"
            ledger.write_text(
                "| No | UI | 不足 | あるべき姿 | 設計/階層監査観点 | 現判定 |\n"
                "| ---: | --- | --- | --- | --- | --- |\n"
                "| 01a | text follow-up | pending | ok | ok | manual_acceptance_pending |\n",
                encoding="utf-8",
            )
            evidence = write_evidence(root)
            approval = write_approved_log(root)

            with self.assertRaisesRegex(ValueError, "ledger row"):
                complete_next_manual_acceptance(
                    manifest,
                    ledger,
                    evidence,
                    approval,
                    "hiroyuki",
                    "2026-06-15T12:00:00+09:00",
                )

            manifest_payload = json.loads(manifest.read_text(encoding="utf-8"))
            text = next(entry for entry in manifest_payload["ui"] if entry["page"] == "text")
            self.assertEqual("partial", text["audit_status"])

    def test_rejects_pending_dependency_before_writing_approval_log(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_blocked_manifest(root)
            ledger = write_ledger(root)
            evidence = write_evidence(root)
            approval = root / "approval.json"

            with self.assertRaisesRegex(ValueError, "checkbox depends on pending pages: text"):
                complete_next_manual_acceptance(
                    manifest,
                    ledger,
                    evidence,
                    approval,
                    "hiroyuki",
                    "2026-06-15T12:00:00+09:00",
                )

            self.assertFalse(approval.exists())

    def test_rejects_missing_user_approval_metadata(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            ledger = write_ledger(root)
            evidence = write_evidence(root)

            with self.assertRaisesRegex(ValueError, "approved_by"):
                complete_next_manual_acceptance(
                    manifest,
                    ledger,
                    evidence,
                    root / "approval.json",
                    "",
                    "2026-06-15T12:00:00+09:00",
                )

    def test_rejects_non_iso_approved_at_before_writing_approval_log(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            ledger = write_ledger(root)
            evidence = write_evidence(root)
            approval = root / "approval.json"

            with self.assertRaisesRegex(ValueError, "approved_at"):
                complete_next_manual_acceptance(
                    manifest,
                    ledger,
                    evidence,
                    approval,
                    "hiroyuki",
                    "2026-06-15T12:00:00",
                )

            self.assertFalse(approval.exists())

    def test_reports_no_pending_page_without_writing(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = root / "manifest.json"
            manifest.write_text(
                json.dumps({"ui": [{"page": "text", "audit_status": "verified", "gaps": []}]}),
                encoding="utf-8",
            )
            output = complete_next_manual_acceptance(
                manifest,
                root / "ledger.md",
                root / "evidence.json",
                root / "approval.json",
                "hiroyuki",
                "2026-06-15T12:00:00+09:00",
            )

            self.assertEqual(["no pending manual acceptance page"], output)
