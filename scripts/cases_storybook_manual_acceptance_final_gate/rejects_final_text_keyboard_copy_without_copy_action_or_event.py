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


class RejectsFinalTextKeyboardCopyWithoutCopyActionOrEventMethods:
    def test_rejects_final_text_keyboard_copy_without_copy_action_or_event(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            approval, evidence = write_final_approval_and_evidence(root)
            evidence_entries = json.loads(evidence.read_text(encoding="utf-8"))
            text = next(entry for entry in evidence_entries if entry["page"] == "text")
            copy = next(
                item
                for item in text["audit_evidence"]
                if item["check"] == "text_keyboard_copy"
            )
            copy["action"] = "none"
            copy["event"] = "none"
            copy["state"] = "idle"
            evidence.write_text(json.dumps(evidence_entries), encoding="utf-8")

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "text: final evidence text_keyboard_copy must include action copy_selection",
                failures,
            )
            self.assertIn(
                "text: final evidence text_keyboard_copy must include event clipboard_copy",
                failures,
            )
            self.assertIn(
                "text: final evidence text_keyboard_copy must include state clipboard=selected_text",
                failures,
            )

    def test_rejects_final_evidence_with_duplicate_manifest_check(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            approval, evidence = write_final_approval_and_evidence(root)
            evidence_entries = json.loads(evidence.read_text(encoding="utf-8"))
            checkbox = next(entry for entry in evidence_entries if entry["page"] == "checkbox")
            checkbox["audit_evidence"].append(
                {
                    "check": "row_click",
                    "passed": True,
                }
            )
            evidence.write_text(json.dumps(evidence_entries), encoding="utf-8")

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "checkbox: final evidence check row_click is duplicated",
                failures,
            )

    def test_rejects_final_evidence_with_unexpected_check(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            approval, evidence = write_final_approval_and_evidence(root)
            evidence_entries = json.loads(evidence.read_text(encoding="utf-8"))
            checkbox = next(entry for entry in evidence_entries if entry["page"] == "checkbox")
            checkbox["audit_evidence"].append(
                {
                    "check": "checkbox_extra_check",
                    "passed": True,
                }
            )
            evidence.write_text(json.dumps(evidence_entries), encoding="utf-8")

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "checkbox: final evidence has unexpected check checkbox_extra_check",
                failures,
            )

    def test_rejects_checkbox_final_evidence_without_pointer_state_payload(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            approval, evidence = write_final_approval_and_evidence(root)
            evidence_entries = json.loads(evidence.read_text(encoding="utf-8"))
            checkbox = next(entry for entry in evidence_entries if entry["page"] == "checkbox")
            for item in checkbox["audit_evidence"]:
                if item["check"] in ("row_click", "checkbox_pointer_checks_both_rows"):
                    item.pop("operation_kind", None)
                    item.pop("action", None)
                    item.pop("event", None)
                    item.pop("body_pixel_diff", None)
            evidence.write_text(json.dumps(evidence_entries), encoding="utf-8")

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "checkbox: final evidence row_click must include operation_kind pointer",
                failures,
            )
            self.assertIn(
                "checkbox: final evidence row_click must include action checkbox_toggle",
                failures,
            )
            self.assertIn(
                "checkbox: final evidence row_click must include event checked_changed",
                failures,
            )
            self.assertIn(
                "checkbox: final evidence row_click must include positive body_pixel_diff",
                failures,
            )
            self.assertIn(
                "checkbox: final evidence checkbox_pointer_checks_both_rows must include operation_kind pointer",
                failures,
            )
