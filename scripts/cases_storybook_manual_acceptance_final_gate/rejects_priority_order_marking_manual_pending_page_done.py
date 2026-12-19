from __future__ import annotations
import tempfile
from pathlib import Path
from storybook_manual_acceptance_final_gate import (
    APPROVAL_LOG_PATH,
    EVIDENCE_PATH,
    manual_acceptance_final_gate_failures,
)
from .acceptance_observations_for import write_verified_manifest_and_ledger
from .approval_entry import write_final_approval_and_evidence
from .manifest import write_manifest


class RejectsPriorityOrderMarkingManualPendingPageDoneMethods:
    def test_rejects_priority_order_marking_manual_pending_page_done(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = root / "manifest.json"
            priority = root / "priority.md"
            write_manifest(
                manifest,
                '"ui":[{'
                '"page":"text",'
                '"audit_status":"partial",'
                '"manual_acceptance_order":10,'
                '"dependency_layer":"foundation-text-selection",'
                '"depends_on":[],'
                '"required_operations":["pointer","drag","keyboard"],'
                '"minimum_observation_frames":1,'
                '"acceptance_checks":["text_drag_selection"],'
                '"acceptance_observations":["drag text"],'
                '"gaps":["manual_acceptance_pending: user confirmation"]'
                "}]",
            )
            priority.write_text(
                "| priority | menu page | leaf change | 実装状況 | DoD 状況 | 次アクション | 並べ替え理由 |\n"
                "| --- | --- | --- | --- | --- | --- | --- |\n"
                "| SB-010 | `text` | `storybook-page-text` | page別描画あり | 完了 | 完了 | text |\n",
                encoding="utf-8",
            )

            failures = manual_acceptance_final_gate_failures(
                manifest,
                priority_order_path=priority,
            )

            self.assertIn(
                "text: priority order DoD status must not be 完了 while manual acceptance is pending",
                failures,
            )
            self.assertIn(
                "text: priority order next action must not be 完了 while manual acceptance is pending",
                failures,
            )

    def test_rejects_required_ledger_row_without_verified_status_after_pending_is_cleared(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            ledger_source = ledger.read_text(encoding="utf-8")
            ledger.write_text(
                ledger_source.replace(
                    "| 2 | checkbox | Storybook ユーザー確認済み。 | ok | ok | 実証済み |",
                    "| 2 | checkbox | Storybook ユーザー確認済み。 | ok | ok | partial |",
                ),
                encoding="utf-8",
            )
            approval, evidence = write_final_approval_and_evidence(root)

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "checkbox: ledger manual acceptance must be 実証済み at line 3",
                failures,
            )

    def test_rejects_required_ledger_main_row_missing_even_when_follow_up_exists(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            ledger_source = ledger.read_text(encoding="utf-8")
            ledger.write_text(
                ledger_source.replace(
                    "| 2 | checkbox | Storybook ユーザー確認済み。 | ok | ok | 実証済み |\n",
                    "",
                )
                + "| 99 | checkbox follow-up: glyph | Storybook ユーザー確認済み。 | ok | ok | 実証済み |\n",
                encoding="utf-8",
            )
            approval, evidence = write_final_approval_and_evidence(root)

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "checkbox: ledger manual acceptance row is missing",
                failures,
            )

    def test_accepts_when_manifest_and_ledger_have_no_pending_gap(self) -> None:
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
                "| 10 | checkbox | Storybook ユーザー確認済み。 | ok | ok | 実証済み |\n",
                encoding="utf-8",
            )

            self.assertEqual([], manual_acceptance_final_gate_failures(manifest, ledger))

    def test_rejects_missing_final_approval_after_pending_is_cleared(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            approval = root / "missing-approval.json"
            evidence = root / "missing-evidence.json"

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(f"{approval}: approval log is missing", failures)
            self.assertIn(f"{evidence}: manual acceptance evidence is missing", failures)
            self.assertIn("checkbox: final approval entry is missing", failures)
