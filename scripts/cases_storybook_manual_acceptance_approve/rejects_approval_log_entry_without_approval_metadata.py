from __future__ import annotations
import json
import tempfile
from pathlib import Path
from storybook_manual_acceptance_approve import approve_manual_acceptance
from .blocked_manifest import write_approval, write_evidence, write_ledger
from .evidence_item_for import write_manifest


class RejectsApprovalLogEntryWithoutApprovalMetadataMethods:
    def test_rejects_approval_log_entry_without_approval_metadata(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            ledger = write_ledger(root)
            evidence = write_evidence(root)
            approval = root / "approval.json"
            approval.write_text(
                json.dumps([{"page": "text", "approved": False}]),
                encoding="utf-8",
            )

            with self.assertRaisesRegex(ValueError, "approved=true"):
                approve_manual_acceptance(manifest, ledger, evidence, approval, {"text"})

    def test_rejects_approval_log_entry_with_stale_checklist(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            ledger = write_ledger(root)
            evidence = write_evidence(root)
            approval = root / "approval.json"
            approval.write_text(
                json.dumps(
                    [
                        {
                            "page": "text",
                            "approved": True,
                            "approved_by": "user",
                            "approved_at": "2026-06-15T00:00:00+09:00",
                            "acceptance_checks": ["old_check"],
                            "acceptance_observations": ["old observation"],
                        }
                    ]
                ),
                encoding="utf-8",
            )

            with self.assertRaisesRegex(ValueError, "acceptance_checks"):
                approve_manual_acceptance(manifest, ledger, evidence, approval, {"text"})

    def test_rejects_approval_log_entry_with_stale_evidence_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            ledger = write_ledger(root)
            evidence = write_evidence(root)
            approval = write_approval(root)
            approvals = json.loads(approval.read_text(encoding="utf-8"))
            text = next(entry for entry in approvals if entry["page"] == "text")
            text["acceptance_evidence_contract"] = [
                {"check": "text_drag_selection", "state": "idle"}
            ]
            approval.write_text(json.dumps(approvals), encoding="utf-8")

            with self.assertRaisesRegex(ValueError, "acceptance_evidence_contract"):
                approve_manual_acceptance(manifest, ledger, evidence, approval, {"text"})

    def test_rejects_approval_log_entry_with_stale_manual_gate(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            ledger = write_ledger(root)
            evidence = write_evidence(root)
            approval = write_approval(root)
            approvals = json.loads(approval.read_text(encoding="utf-8"))
            text = next(entry for entry in approvals if entry["page"] == "text")
            text["manual_gate"] = "approved without user confirmation"
            approval.write_text(json.dumps(approvals), encoding="utf-8")

            with self.assertRaisesRegex(ValueError, "manual_gate"):
                approve_manual_acceptance(manifest, ledger, evidence, approval, {"text"})

    def test_rejects_approval_log_entry_with_stale_command(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            ledger = write_ledger(root)
            evidence = write_evidence(root)
            approval = write_approval(root, pages=("text", "checkbox"))
            approvals = json.loads(approval.read_text(encoding="utf-8"))
            text = next(entry for entry in approvals if entry["page"] == "text")
            text["command"] = "old command"
            text["smoke_command"] = "old smoke"
            text["minimum_observation_frames"] = 99
            approval.write_text(json.dumps(approvals), encoding="utf-8")

            with self.assertRaisesRegex(ValueError, "command"):
                approve_manual_acceptance(manifest, ledger, evidence, approval, {"text"})

    def test_rejects_approval_log_with_duplicate_page_before_manifest_update(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            ledger = write_ledger(root)
            evidence = write_evidence(root)
            approval = write_approval(root)
            approvals = json.loads(approval.read_text(encoding="utf-8"))
            approvals.append(approvals[0])
            approval.write_text(json.dumps(approvals), encoding="utf-8")

            with self.assertRaisesRegex(ValueError, "text: user approval entry is duplicated"):
                approve_manual_acceptance(manifest, ledger, evidence, approval, {"text"})

            manifest_payload = json.loads(manifest.read_text(encoding="utf-8"))
            text_entry = next(item for item in manifest_payload["ui"] if item["page"] == "text")
            self.assertEqual("partial", text_entry["audit_status"])

    def test_rejects_approval_log_with_unexpected_page_before_manifest_update(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            ledger = write_ledger(root)
            evidence = write_evidence(root)
            approval = write_approval(root)
            approvals = json.loads(approval.read_text(encoding="utf-8"))
            approvals.append({"page": "button", "approved": True})
            approval.write_text(json.dumps(approvals), encoding="utf-8")

            with self.assertRaisesRegex(ValueError, "button: user approval has unexpected page"):
                approve_manual_acceptance(manifest, ledger, evidence, approval, {"text"})

            manifest_payload = json.loads(manifest.read_text(encoding="utf-8"))
            text_entry = next(item for item in manifest_payload["ui"] if item["page"] == "text")
            self.assertEqual("partial", text_entry["audit_status"])
