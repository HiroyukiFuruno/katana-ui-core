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


class RejectsTextFinalEvidenceWithoutSelectionOrClipboardPayloadMethods:
    def test_rejects_text_final_evidence_without_selection_or_clipboard_payload(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            approval, evidence = write_final_approval_and_evidence(root)
            evidence_entries = json.loads(evidence.read_text(encoding="utf-8"))
            text = next(entry for entry in evidence_entries if entry["page"] == "text")
            for item in text["audit_evidence"]:
                item.pop("body_pixel_diff", None)
                item.pop("clipboard_text_len", None)
            evidence.write_text(json.dumps(evidence_entries), encoding="utf-8")

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "text: final evidence text_drag_selection must include positive body_pixel_diff",
                failures,
            )
            self.assertIn(
                "text: final evidence text_keyboard_copy must include positive clipboard_text_len",
                failures,
            )

    def test_rejects_text_final_evidence_without_operation_kind(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            approval, evidence = write_final_approval_and_evidence(root)
            evidence_entries = json.loads(evidence.read_text(encoding="utf-8"))
            text = next(entry for entry in evidence_entries if entry["page"] == "text")
            for item in text["audit_evidence"]:
                item.pop("operation_kind", None)
            evidence.write_text(json.dumps(evidence_entries), encoding="utf-8")

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "text: final evidence text_drag_selection must include operation_kind drag",
                failures,
            )
            self.assertIn(
                "text: final evidence text_keyboard_copy must include operation_kind keyboard",
                failures,
            )

    def test_rejects_text_zero_distance_final_evidence_with_selection_action(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            approval, evidence = write_final_approval_and_evidence(root)
            evidence_entries = json.loads(evidence.read_text(encoding="utf-8"))
            text = next(entry for entry in evidence_entries if entry["page"] == "text")
            zero = next(
                item
                for item in text["audit_evidence"]
                if item["check"] == "text_zero_distance_drag_no_selection"
            )
            zero["action"] = "select_text"
            zero["event"] = "text_selection_changed"
            zero["state"] = "selecting"
            evidence.write_text(json.dumps(evidence_entries), encoding="utf-8")

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "text: final evidence text_zero_distance_drag_no_selection must include action none",
                failures,
            )
            self.assertIn(
                "text: final evidence text_zero_distance_drag_no_selection must include event none",
                failures,
            )
            self.assertIn(
                "text: final evidence text_zero_distance_drag_no_selection must include state idle",
                failures,
            )

    def test_rejects_final_approval_and_evidence_that_omit_manifest_observation(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            approval, evidence = write_final_approval_and_evidence(root)
            approvals = json.loads(approval.read_text(encoding="utf-8"))
            evidence_entries = json.loads(evidence.read_text(encoding="utf-8"))
            approval_checkbox = next(entry for entry in approvals if entry["page"] == "checkbox")
            evidence_checkbox = next(
                entry for entry in evidence_entries if entry["page"] == "checkbox"
            )
            approval_checkbox["acceptance_observations"] = []
            evidence_checkbox["acceptance_observations"] = []
            approval.write_text(json.dumps(approvals), encoding="utf-8")
            evidence.write_text(json.dumps(evidence_entries), encoding="utf-8")

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "checkbox: final approval observations do not match manifest",
                failures,
            )
            self.assertIn(
                "checkbox: final evidence observations do not match manifest",
                failures,
            )
