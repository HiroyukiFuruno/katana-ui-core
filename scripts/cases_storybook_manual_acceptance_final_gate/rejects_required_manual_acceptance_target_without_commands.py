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


class RejectsRequiredManualAcceptanceTargetWithoutCommandsMethods:
    def test_rejects_required_manual_acceptance_target_without_commands(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            payload = json.loads(manifest.read_text(encoding="utf-8"))
            text = next(entry for entry in payload["ui"] if entry["page"] == "text")
            text.pop("command")
            text.pop("smoke_command")
            manifest.write_text(json.dumps(payload), encoding="utf-8")
            approval, evidence = write_final_approval_and_evidence(root)

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn("text: manifest command must match manual acceptance contract", failures)
            self.assertIn(
                "text: manifest smoke_command must match manual acceptance contract",
                failures,
            )

    def test_rejects_required_manual_acceptance_target_with_reduced_acceptance_checks(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            payload = json.loads(manifest.read_text(encoding="utf-8"))
            progress = next(entry for entry in payload["ui"] if entry["page"] == "progress-bar")
            progress["acceptance_checks"] = [
                "progress_preview_click",
                "progress_timed_tick",
                "progress_timed_cycle",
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
                "progress-bar: manifest acceptance_checks must match manual acceptance contract: progress_preview_click, progress_timed_tick, progress_timed_cycle, progress_indeterminate_segment_motion",
                failures,
            )

    def test_rejects_text_manual_acceptance_without_copy_check(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            payload = json.loads(manifest.read_text(encoding="utf-8"))
            text = next(entry for entry in payload["ui"] if entry["page"] == "text")
            text["acceptance_checks"] = ["text_drag_selection"]
            manifest.write_text(json.dumps(payload), encoding="utf-8")
            approval, evidence = write_final_approval_and_evidence(root)

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "text: manifest acceptance_checks must match manual acceptance contract: text_drag_selection, text_keyboard_copy, text_keyboard_paste, text_zero_distance_drag_no_selection",
                failures,
            )

    def test_rejects_text_manual_acceptance_without_zero_distance_drag_check(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            payload = json.loads(manifest.read_text(encoding="utf-8"))
            text = next(entry for entry in payload["ui"] if entry["page"] == "text")
            text["acceptance_checks"] = [
                "text_drag_selection",
                "text_keyboard_copy",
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
                "text: manifest acceptance_checks must match manual acceptance contract: text_drag_selection, text_keyboard_copy, text_keyboard_paste, text_zero_distance_drag_no_selection",
                failures,
            )

    def test_rejects_text_manual_acceptance_without_zero_distance_drag_observation(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            payload = json.loads(manifest.read_text(encoding="utf-8"))
            text = next(entry for entry in payload["ui"] if entry["page"] == "text")
            text["acceptance_observations"] = [
                "Drag creates a visible text selection highlight",
                "Copy exports selected text",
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
                "text: manifest acceptance_observations must match manual acceptance contract: Drag creates a visible text selection highlight; Copy exports selected text; Zero-distance drag does not create a selection action, highlight, or copy payload",
                failures,
            )
