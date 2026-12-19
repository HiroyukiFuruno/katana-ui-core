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
from .approval_entry import write_final_approval_and_evidence


class RejectsFinalApprovalThatOmitsManifestEvidenceContractMethods:
    def test_rejects_final_approval_that_omits_manifest_evidence_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            approval, evidence = write_final_approval_and_evidence(root)
            approvals = json.loads(approval.read_text(encoding="utf-8"))
            text = next(entry for entry in approvals if entry["page"] == "text")
            text["acceptance_evidence_contract"] = []
            approval.write_text(json.dumps(approvals), encoding="utf-8")

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "text: final approval acceptance_evidence_contract does not match manifest",
                failures,
            )

    def test_rejects_final_approval_that_changes_manual_gate(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            approval, evidence = write_final_approval_and_evidence(root)
            approvals = json.loads(approval.read_text(encoding="utf-8"))
            text = next(entry for entry in approvals if entry["page"] == "text")
            text["manual_gate"] = "approved without user confirmation"
            approval.write_text(json.dumps(approvals), encoding="utf-8")

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "text: final approval manual_gate must match manual acceptance contract",
                failures,
            )

    def test_rejects_final_approval_and_evidence_with_reduced_minimum_frames(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            approval, evidence = write_final_approval_and_evidence(root)
            approvals = json.loads(approval.read_text(encoding="utf-8"))
            evidence_entries = json.loads(evidence.read_text(encoding="utf-8"))
            approval_progress = next(
                entry for entry in approvals if entry["page"] == "progress-bar"
            )
            evidence_progress = next(
                entry for entry in evidence_entries if entry["page"] == "progress-bar"
            )
            approval_progress["minimum_observation_frames"] = 1
            evidence_progress["minimum_observation_frames"] = 1
            approval.write_text(json.dumps(approvals), encoding="utf-8")
            evidence.write_text(json.dumps(evidence_entries), encoding="utf-8")

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "progress-bar: final approval minimum_observation_frames must match manifest",
                failures,
            )
            self.assertIn(
                "progress-bar: final evidence minimum_observation_frames must match manifest",
                failures,
            )

    def test_rejects_final_evidence_that_omits_manifest_check(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            approval, evidence = write_final_approval_and_evidence(root)
            evidence_entries = json.loads(evidence.read_text(encoding="utf-8"))
            checkbox = next(entry for entry in evidence_entries if entry["page"] == "checkbox")
            checkbox["audit_evidence"] = []
            evidence.write_text(json.dumps(evidence_entries), encoding="utf-8")

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "checkbox: final evidence missing check row_click",
                failures,
            )

    def test_rejects_final_text_drag_evidence_without_selection_action_or_event(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            approval, evidence = write_final_approval_and_evidence(root)
            evidence_entries = json.loads(evidence.read_text(encoding="utf-8"))
            text = next(entry for entry in evidence_entries if entry["page"] == "text")
            drag = next(
                item
                for item in text["audit_evidence"]
                if item["check"] == "text_drag_selection"
            )
            drag["action"] = "none"
            drag["event"] = "none"
            drag["state"] = "idle"
            evidence.write_text(json.dumps(evidence_entries), encoding="utf-8")

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "text: final evidence text_drag_selection must include action select_text",
                failures,
            )
            self.assertIn(
                "text: final evidence text_drag_selection must include event text_selection_changed",
                failures,
            )
            self.assertIn(
                "text: final evidence text_drag_selection must include state selection=active",
                failures,
            )
