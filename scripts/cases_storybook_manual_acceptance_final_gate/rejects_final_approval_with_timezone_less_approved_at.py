from __future__ import annotations
import json
import tempfile
from pathlib import Path
from storybook_manual_acceptance_final_gate import (
    APPROVAL_LOG_PATH,
    EVIDENCE_PATH,
    manual_acceptance_final_gate_failures,
)
from .acceptance_observations_for import write_verified_manifest_and_ledger
from .approval_entry import approval_entry, evidence_entry, write_final_approval_and_evidence
from .manifest import write_manifest


class RejectsFinalApprovalWithTimezoneLessApprovedAtMethods:
    def test_rejects_final_approval_with_timezone_less_approved_at(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            approval, evidence = write_final_approval_and_evidence(root)
            approvals = json.loads(approval.read_text(encoding="utf-8"))
            checkbox = next(entry for entry in approvals if entry["page"] == "checkbox")
            checkbox["approved_at"] = "2026-06-15T12:00:00"
            approval.write_text(json.dumps(approvals), encoding="utf-8")

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "checkbox: final approval approved_at must include timezone",
                failures,
            )

    def test_rejects_unexpected_final_approval_or_evidence_page(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            approval, evidence = write_final_approval_and_evidence(root)
            approvals = json.loads(approval.read_text(encoding="utf-8"))
            evidence_entries = json.loads(evidence.read_text(encoding="utf-8"))
            approvals.append(approval_entry("button"))
            evidence_entries.append(evidence_entry("button"))
            approval.write_text(json.dumps(approvals), encoding="utf-8")
            evidence.write_text(json.dumps(evidence_entries), encoding="utf-8")

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn("button: final approval has unexpected page", failures)
            self.assertIn("button: final evidence has unexpected page", failures)

    def test_rejects_duplicate_final_approval_or_evidence_page(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            approval, evidence = write_final_approval_and_evidence(root)
            approvals = json.loads(approval.read_text(encoding="utf-8"))
            evidence_entries = json.loads(evidence.read_text(encoding="utf-8"))
            approvals.append(approval_entry("checkbox"))
            evidence_entries.append(evidence_entry("checkbox"))
            approval.write_text(json.dumps(approvals), encoding="utf-8")
            evidence.write_text(json.dumps(evidence_entries), encoding="utf-8")

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn("checkbox: final approval entry is duplicated", failures)
            self.assertIn("checkbox: final evidence entry is duplicated", failures)

    def test_rejects_final_approval_outside_dependency_order(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            approval, evidence = write_final_approval_and_evidence(root)
            approvals = json.loads(approval.read_text(encoding="utf-8"))
            approvals = list(reversed(approvals))
            approval.write_text(json.dumps(approvals), encoding="utf-8")

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "final approval order must match manual acceptance dependency order: text, checkbox, progress-bar, tooltip, modal, tree-view",
                failures,
            )

    def test_rejects_final_evidence_outside_dependency_order(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            approval, evidence = write_final_approval_and_evidence(root)
            evidence_entries = json.loads(evidence.read_text(encoding="utf-8"))
            evidence_entries = list(reversed(evidence_entries))
            evidence.write_text(json.dumps(evidence_entries), encoding="utf-8")

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "final evidence order must match manual acceptance dependency order: text, checkbox, progress-bar, tooltip, modal, tree-view",
                failures,
            )

    def test_accepts_final_approval_and_evidence_for_required_pages(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            approval, evidence = write_final_approval_and_evidence(root)

            self.assertEqual(
                [],
                manual_acceptance_final_gate_failures(manifest, ledger, approval, evidence),
            )

    def test_rejects_invalid_manifest_ui_shape(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            manifest = Path(tmp) / "manifest.json"
            write_manifest(manifest, '"ui":{}')

            failures = manual_acceptance_final_gate_failures(manifest)

            self.assertEqual([f"{manifest}: ui must be a list"], failures)
