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


class RejectsRequiredManualAcceptanceTargetMissingFromManifestMethods:
    def test_rejects_required_manual_acceptance_target_missing_from_manifest(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root, pages=("checkbox",))
            approval, evidence = write_final_approval_and_evidence(root)

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "text: required manual acceptance target is missing from manifest",
                failures,
            )

    def test_rejects_required_manual_acceptance_target_without_checks_or_observations(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            payload = json.loads(manifest.read_text(encoding="utf-8"))
            checkbox = next(entry for entry in payload["ui"] if entry["page"] == "checkbox")
            checkbox["acceptance_checks"] = []
            checkbox["acceptance_observations"] = []
            manifest.write_text(json.dumps(payload), encoding="utf-8")
            approval, evidence = write_final_approval_and_evidence(root)

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn("checkbox: manifest acceptance_checks must not be empty", failures)
            self.assertIn(
                "checkbox: manifest acceptance_observations must not be empty",
                failures,
            )

    def test_rejects_required_manual_acceptance_target_without_verified_status(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            payload = json.loads(manifest.read_text(encoding="utf-8"))
            checkbox = next(entry for entry in payload["ui"] if entry["page"] == "checkbox")
            checkbox["audit_status"] = "partial"
            manifest.write_text(json.dumps(payload), encoding="utf-8")
            approval, evidence = write_final_approval_and_evidence(root)

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "checkbox: manifest audit_status must be verified after manual acceptance",
                failures,
            )

    def test_rejects_required_manual_acceptance_target_without_dependency_order_metadata(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            payload = json.loads(manifest.read_text(encoding="utf-8"))
            checkbox = next(entry for entry in payload["ui"] if entry["page"] == "checkbox")
            checkbox["manual_acceptance_order"] = 5
            checkbox["depends_on"] = []
            manifest.write_text(json.dumps(payload), encoding="utf-8")
            approval, evidence = write_final_approval_and_evidence(root)

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "checkbox: manifest manual_acceptance_order must be 20",
                failures,
            )
            self.assertIn(
                "checkbox: manifest depends_on must match manual acceptance dependency order: text",
                failures,
            )

    def test_rejects_required_manual_acceptance_target_without_operation_metadata(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            payload = json.loads(manifest.read_text(encoding="utf-8"))
            progress = next(entry for entry in payload["ui"] if entry["page"] == "progress-bar")
            progress["dependency_layer"] = ""
            progress["required_operations"] = ["pointer"]
            progress["minimum_observation_frames"] = 1
            manifest.write_text(json.dumps(payload), encoding="utf-8")
            approval, evidence = write_final_approval_and_evidence(root)

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "progress-bar: manifest dependency_layer must be feedback-motion-meter",
                failures,
            )
            self.assertIn(
                "progress-bar: manifest required_operations must match manual acceptance contract: pointer, timed_tick",
                failures,
            )
            self.assertIn(
                "progress-bar: manifest minimum_observation_frames must be 48",
                failures,
            )
