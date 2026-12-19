from __future__ import annotations
import json
import tempfile
from pathlib import Path
from storybook_manual_acceptance_complete_next import complete_next_manual_acceptance
from storybook_manual_acceptance_queue import manual_acceptance_queue
from .blocked_manifest import write_evidence, write_ledger
from .text_evidence_contract import (
    text_evidence_contract,
    write_approved_log,
    write_manifest,
    write_unapproved_log,
)


class CompletesOnlyNextPendingPageAfterUserOkMethods:
    def test_completes_only_next_pending_page_after_user_ok(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            ledger = write_ledger(root)
            evidence = write_evidence(root)
            approval = write_approved_log(root)

            output = complete_next_manual_acceptance(
                manifest,
                ledger,
                evidence,
                approval,
                "hiroyuki",
                "2026-06-15T12:00:00+09:00",
            )

            manifest_payload = json.loads(manifest.read_text(encoding="utf-8"))
            text = next(entry for entry in manifest_payload["ui"] if entry["page"] == "text")
            checkbox = next(entry for entry in manifest_payload["ui"] if entry["page"] == "checkbox")
            self.assertEqual("verified", text["audit_status"])
            self.assertEqual([], text["gaps"])
            self.assertEqual("partial", checkbox["audit_status"])
            approval_payload = json.loads(approval.read_text(encoding="utf-8"))
            self.assertEqual(["text"], [entry["page"] for entry in approval_payload])
            self.assertIs(approval_payload[0]["approved"], True)
            self.assertEqual(
                [
                    "text_drag_selection",
                    "text_keyboard_copy",
                    "text_zero_distance_drag_no_selection",
                ],
                approval_payload[0]["acceptance_checks"],
            )
            self.assertEqual(
                [
                    "drag text",
                    "copy text",
                    "zero distance drag no-op",
                ],
                approval_payload[0]["acceptance_observations"],
            )
            self.assertEqual(
                text_evidence_contract(),
                approval_payload[0]["acceptance_evidence_contract"],
            )
            self.assertNotIn(
                "checkbox_pointer_checks_both_rows",
                approval_payload[0]["acceptance_checks"],
            )
            self.assertIn("text: manifest partial->verified", output)
            self.assertIn("text: ledger 2 row(s)", output)
            next_queue = manual_acceptance_queue(manifest)
            self.assertEqual(["checkbox"], [entry["page"] for entry in next_queue])

    def test_rejects_without_existing_user_approval_log_before_writing(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            ledger = write_ledger(root)
            evidence = write_evidence(root)
            approval = root / "approval.json"

            with self.assertRaisesRegex(ValueError, "approval"):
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

    def test_rejects_unapproved_template_before_writing(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            ledger = write_ledger(root)
            evidence = write_evidence(root)
            approval = write_unapproved_log(root)

            with self.assertRaisesRegex(ValueError, "approved=true"):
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

    def test_rejects_without_evidence_before_writing_approval_log(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            ledger = write_ledger(root)
            evidence = root / "missing-evidence.json"
            approval = write_approved_log(root)

            with self.assertRaisesRegex(ValueError, "evidence"):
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
