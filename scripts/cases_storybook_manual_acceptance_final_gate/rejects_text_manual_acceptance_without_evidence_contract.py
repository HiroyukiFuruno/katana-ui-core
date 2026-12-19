from __future__ import annotations
import json
import tempfile
from pathlib import Path
from storybook_manual_acceptance_final_gate import (
    APPROVAL_LOG_PATH,
    EVIDENCE_PATH,
    manual_acceptance_final_gate_failures,
)
from .acceptance_observations_for import acceptance_observations_for, write_verified_manifest_and_ledger
from .approval_entry import write_final_approval_and_evidence


class RejectsTextManualAcceptanceWithoutEvidenceContractMethods:
    def test_rejects_text_manual_acceptance_without_evidence_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            payload = json.loads(manifest.read_text(encoding="utf-8"))
            text = next(entry for entry in payload["ui"] if entry["page"] == "text")
            text["acceptance_evidence_contract"] = []
            manifest.write_text(json.dumps(payload), encoding="utf-8")
            approval, evidence = write_final_approval_and_evidence(root)

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "text: manifest acceptance_evidence_contract must match manual acceptance contract",
                failures,
            )

    def test_rejects_progress_bar_manual_acceptance_without_indeterminate_observation(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            payload = json.loads(manifest.read_text(encoding="utf-8"))
            progress = next(entry for entry in payload["ui"] if entry["page"] == "progress-bar")
            progress["acceptance_observations"] = [
                "preview click advances meter from 65% to 82%",
                "meter advances from 65% to 82%",
                "meter cycles back to 0% after max",
            ]
            manifest.write_text(json.dumps(payload), encoding="utf-8")
            approval, evidence = write_final_approval_and_evidence(root)

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "progress-bar: manifest acceptance_observations must match manual acceptance contract: preview click advances meter from 65% to 82%; meter advances from 65% to 82%; meter cycles back to 0% after max; indeterminate segment visibly moves on timed tick",
                failures,
            )

    def test_rejects_tooltip_manual_acceptance_without_bubble_geometry_observation(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            payload = json.loads(manifest.read_text(encoding="utf-8"))
            tooltip = next(entry for entry in payload["ui"] if entry["page"] == "tooltip")
            tooltip["acceptance_observations"] = acceptance_observations_for("tooltip")[:-1]
            manifest.write_text(json.dumps(payload), encoding="utf-8")
            approval, evidence = write_final_approval_and_evidence(root)

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "tooltip: manifest acceptance_observations must match manual acceptance contract: preview trigger opens the tooltip surface; hover opens the tooltip surface without repeated event spam; hover leave closes the tooltip surface without a click-like replacement event; focus opens the tooltip surface through the core focus path; window-level hover clear closes an open tooltip when the pointer leaves the window; hover bubble remains inside the preview component and visually covers the anchor center",
                failures,
            )

    def test_rejects_modal_manual_acceptance_without_focus_trap_observation(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            payload = json.loads(manifest.read_text(encoding="utf-8"))
            modal = next(entry for entry in payload["ui"] if entry["page"] == "modal")
            modal["acceptance_observations"] = acceptance_observations_for("modal")[:-1]
            manifest.write_text(json.dumps(payload), encoding="utf-8")
            approval, evidence = write_final_approval_and_evidence(root)

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "modal: manifest acceptance_observations must match manual acceptance contract: preview action changes the modal open/closed surface; Escape closes the modal through the core modal action; closed modal state removes backdrop/dialog/native/close surfaces from the preview; Escape after a closed modal is ignored without emitting another close event; focus operation enters the modal focus trap",
                failures,
            )

    def test_rejects_tree_view_manual_acceptance_without_scroll_retention_observation(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            payload = json.loads(manifest.read_text(encoding="utf-8"))
            tree = next(entry for entry in payload["ui"] if entry["page"] == "tree-view")
            tree["acceptance_observations"] = acceptance_observations_for("tree-view")[:-1]
            manifest.write_text(json.dumps(payload), encoding="utf-8")
            approval, evidence = write_final_approval_and_evidence(root)

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "tree-view: manifest acceptance_observations must match manual acceptance contract: row click toggles or selects a tree item; keyboard selection updates the selected item; focus targets the tree row; hover targets the tree row without repeated event spam; context menu opens on a tree row; clicking after scroll keeps the visible tree offset instead of jumping to the top",
                failures,
            )
