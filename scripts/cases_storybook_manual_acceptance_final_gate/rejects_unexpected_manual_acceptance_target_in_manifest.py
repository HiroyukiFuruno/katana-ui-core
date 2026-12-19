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


class RejectsUnexpectedManualAcceptanceTargetInManifestMethods:
    def test_rejects_unexpected_manual_acceptance_target_in_manifest(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(
                root,
                pages=(
                    "text",
                    "checkbox",
                    "progress-bar",
                    "tooltip",
                    "modal",
                    "tree-view",
                    "button",
                ),
            )
            approval, evidence = write_final_approval_and_evidence(root)

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "button: manifest has unexpected manual acceptance target",
                failures,
            )

    def test_ignores_non_manual_acceptance_manifest_pages_after_pending_is_cleared(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            payload = json.loads(manifest.read_text(encoding="utf-8"))
            payload["ui"].append(
                {
                    "page": "button",
                    "audit_status": "verified",
                    "gaps": [],
                }
            )
            manifest.write_text(json.dumps(payload), encoding="utf-8")
            approval, evidence = write_final_approval_and_evidence(root)

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertNotIn(
                "button: manifest has unexpected manual acceptance target",
                failures,
            )
            self.assertEqual([], failures)

    def test_rejects_final_approval_that_does_not_match_evidence(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            approval, evidence = write_final_approval_and_evidence(root)
            approvals = json.loads(approval.read_text(encoding="utf-8"))
            checkbox = next(entry for entry in approvals if entry["page"] == "checkbox")
            checkbox["smoke_command"] = "old smoke"
            approval.write_text(json.dumps(approvals), encoding="utf-8")

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "checkbox: final approval smoke_command does not match evidence",
                failures,
            )

    def test_rejects_final_approval_and_evidence_commands_that_do_not_match_manifest(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            approval, evidence = write_final_approval_and_evidence(root)
            approvals = json.loads(approval.read_text(encoding="utf-8"))
            evidence_entries = json.loads(evidence.read_text(encoding="utf-8"))
            approval_text = next(entry for entry in approvals if entry["page"] == "text")
            evidence_text = next(entry for entry in evidence_entries if entry["page"] == "text")
            approval_text["command"] = "rtk cargo run -- --open-window wrong"
            approval_text["smoke_command"] = "rtk cargo run -- --open-window 1 wrong"
            evidence_text["command"] = "rtk cargo run -- --open-window wrong"
            evidence_text["smoke_command"] = "rtk cargo run -- --open-window 1 wrong"
            approval.write_text(json.dumps(approvals), encoding="utf-8")
            evidence.write_text(json.dumps(evidence_entries), encoding="utf-8")

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn("text: final approval command must match manifest", failures)
            self.assertIn("text: final evidence command must match manifest", failures)
            self.assertIn("text: final approval smoke_command must match manifest", failures)
            self.assertIn("text: final evidence smoke_command must match manifest", failures)

    def test_rejects_final_approval_that_omits_manifest_check(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            approval, evidence = write_final_approval_and_evidence(root)
            approvals = json.loads(approval.read_text(encoding="utf-8"))
            checkbox = next(entry for entry in approvals if entry["page"] == "checkbox")
            checkbox["acceptance_checks"] = []
            approval.write_text(json.dumps(approvals), encoding="utf-8")

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "checkbox: final approval acceptance_checks do not match manifest",
                failures,
            )
