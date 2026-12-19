from __future__ import annotations
import json
import tempfile
from pathlib import Path
from storybook_manual_acceptance_mark_approved import mark_manual_acceptance_approved
from storybook_manual_acceptance_approve import approve_manual_acceptance
from .blocked_manifest import (
    write_approval,
    write_evidence,
    write_ledger,
    write_manifest_with_text_already_verified,
)
from .evidence_item_for import write_manifest
from .ledger_with_text_already_verified import write_ledger_with_text_already_verified


class ApprovesOnlyNextPendingPageInManifestAndLedgerMethods:
    def test_approves_only_next_pending_page_in_manifest_and_ledger(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            ledger = write_ledger(root)
            evidence = write_evidence(root)
            approval = write_approval(root)

            output = approve_manual_acceptance(manifest, ledger, evidence, approval, {"text"})

            payload = json.loads(manifest.read_text(encoding="utf-8"))
            checkbox = next(item for item in payload["ui"] if item["page"] == "checkbox")
            text = next(item for item in payload["ui"] if item["page"] == "text")
            self.assertEqual("partial", checkbox["audit_status"])
            self.assertIn("manual_acceptance_pending: checkbox pending", checkbox["gaps"])
            self.assertEqual("verified", text["audit_status"])
            self.assertEqual([], text["gaps"])
            ledger_source = ledger.read_text(encoding="utf-8")
            self.assertIn("| 01 | text | Storybook ユーザー確認済み。 | ok | ok | 実証済み |", ledger_source)
            self.assertIn("| 01a | text follow-up | Storybook ユーザー確認済み。 | ok | ok | 実証済み |", ledger_source)
            self.assertIn("| 10 | checkbox | Storybook ユーザー確認は未完了。 | ok | ok | manual_acceptance_pending |", ledger_source)
            self.assertIn("| 10a | checkbox follow-up | detail | ok | ok | manual_acceptance_pending |", ledger_source)
            self.assertIn("text: manifest partial->verified", output)
            self.assertIn("text: ledger 2 row(s)", output)

    def test_dry_run_reports_without_writing_files(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            ledger = write_ledger(root)
            evidence = write_evidence(root)
            approval = write_approval(root)
            before_manifest = manifest.read_text(encoding="utf-8")
            before_ledger = ledger.read_text(encoding="utf-8")

            output = approve_manual_acceptance(
                manifest,
                ledger,
                evidence,
                approval,
                {"text"},
                dry_run=True,
            )

            self.assertEqual(before_manifest, manifest.read_text(encoding="utf-8"))
            self.assertEqual(before_ledger, ledger.read_text(encoding="utf-8"))
            self.assertIn("dry-run: no files changed", output)

    def test_marked_approval_dry_run_closes_text_and_follow_up_ledger_rows(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            ledger = write_ledger(root)
            evidence = write_evidence(root)
            approval = root / "approval.json"

            mark_output = mark_manual_acceptance_approved(
                manifest,
                approval,
                {"text"},
                "user",
                "2026-06-15T00:00:00+09:00",
            )
            before_manifest = manifest.read_text(encoding="utf-8")
            before_ledger = ledger.read_text(encoding="utf-8")

            output = approve_manual_acceptance(
                manifest,
                ledger,
                evidence,
                approval,
                {"text"},
                dry_run=True,
            )

            self.assertEqual(["text: marked approved"], mark_output)
            self.assertEqual(before_manifest, manifest.read_text(encoding="utf-8"))
            self.assertEqual(before_ledger, ledger.read_text(encoding="utf-8"))
            self.assertIn("text: manifest partial->verified", output)
            self.assertIn("text: ledger 2 row(s)", output)
            self.assertIn("dry-run: no files changed", output)

    def test_allows_previous_page_approval_when_approving_next_pending_page(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest_with_text_already_verified(root)
            ledger = write_ledger_with_text_already_verified(root)
            evidence = write_evidence(root, pages=("text", "checkbox"))
            approval = write_approval(root, pages=("text", "checkbox"))

            output = approve_manual_acceptance(
                manifest,
                ledger,
                evidence,
                approval,
                {"checkbox"},
            )

            payload = json.loads(manifest.read_text(encoding="utf-8"))
            checkbox = next(item for item in payload["ui"] if item["page"] == "checkbox")
            self.assertEqual("verified", checkbox["audit_status"])
            self.assertEqual([], checkbox["gaps"])
            self.assertIn("checkbox: manifest partial->verified", output)

    def test_rejects_page_that_is_not_pending_in_manifest(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            ledger = write_ledger(root)
            evidence = write_evidence(root)
            approval = write_approval(root)

            with self.assertRaisesRegex(ValueError, "button"):
                approve_manual_acceptance(manifest, ledger, evidence, approval, {"button"})

    def test_rejects_approval_without_current_evidence_report(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            ledger = write_ledger(root)
            evidence = root / "missing-evidence.json"
            approval = write_approval(root)

            with self.assertRaisesRegex(ValueError, "evidence"):
                approve_manual_acceptance(manifest, ledger, evidence, approval, {"text"})

    def test_rejects_approval_without_user_approval_log(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            ledger = write_ledger(root)
            evidence = write_evidence(root)
            approval = root / "missing-approval.json"

            with self.assertRaisesRegex(ValueError, "approval"):
                approve_manual_acceptance(manifest, ledger, evidence, approval, {"text"})
