from __future__ import annotations
import json
import tempfile
from pathlib import Path
from storybook_manual_acceptance_approve import approve_manual_acceptance
from .blocked_manifest import write_approval, write_blocked_manifest, write_evidence, write_ledger
from .evidence_item_for import write_manifest


class RejectsFuturePendingApprovalBeforeManifestUpdateMethods:
    def test_rejects_future_pending_approval_before_manifest_update(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            ledger = write_ledger(root)
            evidence = write_evidence(root)
            approval = write_approval(root, pages=("text", "checkbox"))

            with self.assertRaisesRegex(ValueError, "checkbox: user approval has future pending page"):
                approve_manual_acceptance(manifest, ledger, evidence, approval, {"text"})

            manifest_payload = json.loads(manifest.read_text(encoding="utf-8"))
            text_entry = next(item for item in manifest_payload["ui"] if item["page"] == "text")
            self.assertEqual("partial", text_entry["audit_status"])

    def test_rejects_future_pending_evidence_before_manifest_update(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            ledger = write_ledger(root)
            evidence = write_evidence(root, pages=("text", "checkbox"))
            approval = write_approval(root)

            with self.assertRaisesRegex(ValueError, "checkbox: manual acceptance evidence has future pending page"):
                approve_manual_acceptance(manifest, ledger, evidence, approval, {"text"})

            manifest_payload = json.loads(manifest.read_text(encoding="utf-8"))
            text_entry = next(item for item in manifest_payload["ui"] if item["page"] == "text")
            self.assertEqual("partial", text_entry["audit_status"])

    def test_rejects_timezone_less_approved_at_before_manifest_update(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            ledger = write_ledger(root)
            evidence = write_evidence(root)
            approval = write_approval(root)
            approvals = json.loads(approval.read_text(encoding="utf-8"))
            text = next(entry for entry in approvals if entry["page"] == "text")
            text["approved_at"] = "2026-06-15T12:00:00"
            approval.write_text(json.dumps(approvals), encoding="utf-8")

            with self.assertRaisesRegex(ValueError, "approved_at must include timezone"):
                approve_manual_acceptance(manifest, ledger, evidence, approval, {"text"})

            manifest_payload = json.loads(manifest.read_text(encoding="utf-8"))
            text_entry = next(item for item in manifest_payload["ui"] if item["page"] == "text")
            self.assertEqual("partial", text_entry["audit_status"])

    def test_approve_script_does_not_expose_skip_evidence_escape_hatch(self) -> None:
        source = Path("scripts/storybook_manual_acceptance_approve.py").read_text(
            encoding="utf-8"
        )

        self.assertNotIn("skip-evidence", source)
        self.assertNotIn("skip_evidence", source)

    def test_rejects_approval_when_ledger_has_no_pending_row_for_page(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            ledger = write_ledger(root)
            ledger.write_text(
                "\n".join(
                    [
                        "| No | UI | 不足 | あるべき姿 | 設計/階層監査観点 | 現判定 |",
                        "| ---: | --- | --- | --- | --- | --- |",
                        "| 10 | checkbox | Storybook ユーザー確認は未完了。 | ok | ok | manual_acceptance_pending |",
                        "",
                    ]
                ),
                encoding="utf-8",
            )
            evidence = write_evidence(root)
            approval = write_approval(root)

            with self.assertRaisesRegex(ValueError, "ledger row"):
                approve_manual_acceptance(manifest, ledger, evidence, approval, {"text"})

    def test_rejects_approval_when_only_follow_up_ledger_row_is_pending(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            ledger = write_ledger(root)
            ledger.write_text(
                "\n".join(
                    [
                        "| No | UI | 不足 | あるべき姿 | 設計/階層監査観点 | 現判定 |",
                        "| ---: | --- | --- | --- | --- | --- |",
                        "| 01a | text follow-up | Storybook ユーザー確認は未完了。 | ok | ok | manual_acceptance_pending |",
                        "| 10 | checkbox | Storybook ユーザー確認は未完了。 | ok | ok | manual_acceptance_pending |",
                        "",
                    ]
                ),
                encoding="utf-8",
            )
            evidence = write_evidence(root)
            approval = write_approval(root)

            with self.assertRaisesRegex(ValueError, "ledger row"):
                approve_manual_acceptance(manifest, ledger, evidence, approval, {"text"})

    def test_rejects_out_of_order_page(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            ledger = write_ledger(root)
            evidence = write_evidence(root)
            approval = write_approval(root)

            with self.assertRaisesRegex(ValueError, "next pending page is text"):
                approve_manual_acceptance(manifest, ledger, evidence, approval, {"checkbox"})

    def test_rejects_next_page_with_pending_dependency_before_manifest_update(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_blocked_manifest(root)
            ledger = write_ledger(root)
            evidence = write_evidence(root)
            approval = write_approval(root)

            with self.assertRaisesRegex(ValueError, "checkbox depends on pending pages: text"):
                approve_manual_acceptance(manifest, ledger, evidence, approval, {"checkbox"})

            manifest_payload = json.loads(manifest.read_text(encoding="utf-8"))
            checkbox = next(item for item in manifest_payload["ui"] if item["page"] == "checkbox")
            self.assertEqual("partial", checkbox["audit_status"])
