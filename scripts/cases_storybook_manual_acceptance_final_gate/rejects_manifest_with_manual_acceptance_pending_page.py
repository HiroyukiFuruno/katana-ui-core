from __future__ import annotations
import tempfile
from pathlib import Path
from storybook_manual_acceptance_final_gate import (
    APPROVAL_LOG_PATH,
    EVIDENCE_PATH,
    manual_acceptance_final_gate_failures,
)
from .manifest import write_manifest


class RejectsManifestWithManualAcceptancePendingPageMethods:
    def test_rejects_manifest_with_manual_acceptance_pending_page(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            manifest = Path(tmp) / "manifest.json"
            write_manifest(
                manifest,
                '"ui":[{'
                '"page":"checkbox",'
                '"audit_status":"partial",'
                '"manual_acceptance_order":20,'
                '"dependency_layer":"binary-choice-state-display",'
                '"depends_on":["text"],'
                '"required_operations":["pointer","keyboard"],'
                '"minimum_observation_frames":1,'
                '"acceptance_checks":["checkbox_pointer_checks_both_rows"],'
                '"acceptance_observations":["both checked"],'
                '"gaps":["manual_acceptance_pending: user confirmation"]'
                "}]",
            )

            failures = manual_acceptance_final_gate_failures(manifest)

            self.assertEqual(
                ["checkbox: manual acceptance is still pending"],
                failures,
            )

    def test_rejects_invalid_manual_acceptance_queue_contract_as_failure(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            manifest = Path(tmp) / "manifest.json"
            write_manifest(
                manifest,
                '"ui":[{'
                '"page":"text",'
                '"audit_status":"partial",'
                '"manual_acceptance_order":10,'
                '"dependency_layer":"foundation-text-selection",'
                '"depends_on":[],'
                '"required_operations":["pointer","drag","keyboard"],'
                '"minimum_observation_frames":0,'
                '"acceptance_checks":["text_drag_selection"],'
                '"acceptance_observations":["drag text"],'
                '"gaps":["manual_acceptance_pending: user confirmation"]'
                "}]",
            )

            failures = manual_acceptance_final_gate_failures(manifest)

            self.assertEqual(
                [
                    "manifest manual acceptance queue invalid: text: minimum_observation_frames must be a positive integer"
                ],
                failures,
            )

    def test_accepts_manifest_without_manual_acceptance_pending_pages(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            manifest = Path(tmp) / "manifest.json"
            write_manifest(
                manifest,
                '"ui":[{'
                '"page":"checkbox",'
                '"audit_status":"verified",'
                '"gaps":[]'
                "}]",
            )

            self.assertEqual([], manual_acceptance_final_gate_failures(manifest))

    def test_default_release_gate_skips_stale_manual_approval_artifacts_when_queue_is_clear(
        self,
    ) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = root / "manifest.json"
            ledger = root / "ledger.md"
            write_manifest(
                manifest,
                '"ui":[{'
                '"page":"checkbox",'
                '"audit_status":"verified",'
                '"gaps":[]'
                "}]",
            )
            ledger.write_text(
                "| No | UI | 不足 | あるべき姿 | 設計/階層監査観点 | 現判定 |\n"
                "| 10 | checkbox | headless 証跡で検証済み。 | ok | ok | 実証済み |\n",
                encoding="utf-8",
            )

            self.assertEqual(
                [],
                manual_acceptance_final_gate_failures(
                    manifest,
                    ledger,
                    APPROVAL_LOG_PATH,
                    EVIDENCE_PATH,
                ),
            )

    def test_rejects_ledger_pending_even_when_manifest_has_no_pending_gap(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = root / "manifest.json"
            ledger = root / "ledger.md"
            write_manifest(
                manifest,
                '"ui":[{'
                '"page":"checkbox",'
                '"audit_status":"verified",'
                '"gaps":[]'
                "}]",
            )
            ledger.write_text(
                "\n".join(
                    [
                        "| No | UI | 不足 | あるべき姿 | 設計/階層監査観点 | 現判定 |",
                        "| ---: | --- | --- | --- | --- | --- |",
                        "| 10 | checkbox | Storybook ユーザー確認は未完了。 | ok | ok | manual_acceptance_pending |",
                        "",
                    ]
                ),
                encoding="utf-8",
            )

            failures = manual_acceptance_final_gate_failures(manifest, ledger)

            self.assertEqual(
                ["checkbox: ledger manual acceptance is still pending at line 3"],
                failures,
            )
