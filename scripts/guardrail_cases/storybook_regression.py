import tempfile
import unittest
from pathlib import Path
from kuc_guardrails import KucGuardrails
from .fixtures import write_text


class StorybookRegressionTest(unittest.TestCase):
    def test_rejects_storybook_regression_without_manual_acceptance_smoke(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "Justfile",
                "storybook-manual-acceptance-smoke:\n"
                "    PYTHONPATH=scripts python3 scripts/storybook_manual_acceptance_smoke.py\n"
                "storybook-regression: cargo-test storybook-check storybook-smoke storybook-interaction-smoke storybook-requirement-gate\n",
            )

            failures = KucGuardrails(root).storybook_regression_recipe_failures()

            self.assertEqual(
                [
                    "Justfile: storybook-manual-acceptance-approval-template recipe is missing",
                    "Justfile: storybook-manual-acceptance-approval-template must run the approval template script",
                    "Justfile: storybook-manual-acceptance-next recipe is missing",
                    "Justfile: storybook-manual-acceptance-next must run the next script",
                    "Justfile: storybook-manual-acceptance-status recipe is missing",
                    "Justfile: storybook-manual-acceptance-status must run the status script",
                    "Justfile: storybook-manual-acceptance-complete-next recipe is missing",
                    "Justfile: storybook-manual-acceptance-complete-next must run the complete-next script",
                    "Justfile: storybook-manual-acceptance-mark-approved recipe is missing",
                    "Justfile: storybook-manual-acceptance-mark-approved must run the mark-approved script",
                    "Justfile: storybook-manual-acceptance-approve recipe is missing",
                    "Justfile: storybook-manual-acceptance-approve must run the approve script",
                    "Justfile: kuc-guardrails must run python3 scripts/test_next_storybook_page_change.py",
                    "Justfile: kuc-guardrails must run python3 scripts/test_storybook_manual_acceptance_queue.py",
                    "Justfile: kuc-guardrails must run python3 scripts/test_storybook_manual_acceptance_review.py",
                    "Justfile: kuc-guardrails must run python3 scripts/test_storybook_manual_acceptance_status.py",
                    "Justfile: kuc-guardrails must run python3 scripts/test_storybook_manual_acceptance_next.py",
                    "Justfile: kuc-guardrails must run python3 scripts/test_storybook_manual_acceptance_approval_template.py",
                    "Justfile: kuc-guardrails must run python3 scripts/test_storybook_manual_acceptance_complete_next.py",
                    "Justfile: kuc-guardrails must run python3 scripts/test_storybook_manual_acceptance_mark_approved.py",
                    "Justfile: kuc-guardrails must run python3 scripts/test_storybook_manual_acceptance_approve.py",
                    "Justfile: kuc-guardrails must run python3 scripts/test_storybook_manual_acceptance_smoke.py",
                    "Justfile: kuc-guardrails must run python3 scripts/test_storybook_manual_acceptance_final_gate.py",
                    "Justfile: kuc-guardrails must run python3 scripts/test_storybook_interaction_pending_only.py",
                    "Justfile: storybook-manual-acceptance-final-gate recipe is missing",
                    "Justfile: storybook-manual-acceptance-final-gate must run the final gate",
                    "Justfile: storybook-kuc-dod-final recipe is missing",
                    "Justfile: storybook-kuc-dod-final must require final gate and interaction smoke",
                    "Justfile: storybook-interaction-pending-only recipe is missing",
                    "Justfile: storybook-interaction-pending-only must run the pending-only verifier",
                    "scripts/storybook_interaction_pending_only.py: pending-only verifier is missing",
                    "scripts/test_storybook_interaction_pending_only.py: pending-only verifier test is missing",
                    "scripts/storybook_manual_acceptance_final_gate.py: manual acceptance final gate is missing",
                    "scripts/test_storybook_manual_acceptance_final_gate.py: manual acceptance final gate test is missing",
                    "scripts/storybook_manual_acceptance_metadata.py: manual acceptance metadata validator is missing",
                    "Justfile: storybook-manual-acceptance-smoke must regenerate live interaction audit",
                    "Justfile: storybook-regression must include storybook-manual-acceptance-smoke"
                ],
                failures,
            )

    def test_rejects_manual_acceptance_smoke_without_fresh_live_audit(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "Justfile",
                "storybook-manual-acceptance-smoke:\n"
                "    PYTHONPATH=scripts python3 scripts/storybook_manual_acceptance_smoke.py\n"
                "storybook-regression: cargo-test storybook-check storybook-smoke storybook-manual-acceptance-smoke storybook-interaction-smoke storybook-requirement-gate\n",
            )

            failures = KucGuardrails(root).storybook_regression_recipe_failures()

            self.assertIn(
                "Justfile: storybook-manual-acceptance-smoke must regenerate live interaction audit",
                failures,
            )

    def test_accepts_storybook_regression_with_manual_acceptance_smoke(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "Justfile",
                "storybook-manual-acceptance-smoke:\n"
                "    cargo run --release -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- --headless-interaction-audit\n"
                "    PYTHONPATH=scripts python3 scripts/storybook_manual_acceptance_smoke.py\n"
                "storybook-interaction-pending-only:\n"
                "    cargo run --release -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- --headless-interaction-audit\n"
                "    PYTHONPATH=scripts python3 scripts/storybook_interaction_pending_only.py\n"
                "storybook-manual-acceptance-approval-template:\n"
                "    PYTHONPATH=scripts python3 scripts/storybook_manual_acceptance_approval_template.py\n"
                "storybook-manual-acceptance-next:\n"
                "    PYTHONPATH=scripts python3 scripts/storybook_manual_acceptance_next.py\n"
                "storybook-manual-acceptance-status:\n"
                "    PYTHONPATH=scripts python3 scripts/storybook_manual_acceptance_status.py\n"
                "storybook-manual-acceptance-complete-next approved_by approved_at:\n"
                "    PYTHONPATH=scripts python3 scripts/storybook_manual_acceptance_complete_next.py --approved-by \"{{approved_by}}\" --approved-at \"{{approved_at}}\"\n"
                "storybook-manual-acceptance-mark-approved page approved_by approved_at:\n"
                "    PYTHONPATH=scripts python3 scripts/storybook_manual_acceptance_mark_approved.py --page \"{{page}}\" --approved-by \"{{approved_by}}\" --approved-at \"{{approved_at}}\"\n"
                "storybook-manual-acceptance-approve page:\n"
                "    PYTHONPATH=scripts python3 scripts/storybook_manual_acceptance_approve.py --page \"{{page}}\"\n"
                "kuc-guardrails:\n"
                "    python3 scripts/test_next_storybook_page_change.py\n"
                "    python3 scripts/test_storybook_manual_acceptance_queue.py\n"
                "    python3 scripts/test_storybook_manual_acceptance_review.py\n"
                "    python3 scripts/test_storybook_manual_acceptance_status.py\n"
                "    python3 scripts/test_storybook_manual_acceptance_next.py\n"
                "    python3 scripts/test_storybook_manual_acceptance_approval_template.py\n"
                "    python3 scripts/test_storybook_manual_acceptance_complete_next.py\n"
                "    python3 scripts/test_storybook_manual_acceptance_mark_approved.py\n"
                "    python3 scripts/test_storybook_manual_acceptance_approve.py\n"
                "    python3 scripts/test_storybook_manual_acceptance_smoke.py\n"
                "    python3 scripts/test_storybook_manual_acceptance_final_gate.py\n"
                "    python3 scripts/test_storybook_interaction_pending_only.py\n"
                "storybook-manual-acceptance-final-gate:\n"
                "    PYTHONPATH=scripts python3 scripts/storybook_manual_acceptance_final_gate.py\n"
                "storybook-kuc-dod-final: storybook-manual-acceptance-final-gate storybook-interaction-smoke\n"
                "storybook-regression: cargo-test storybook-check storybook-smoke storybook-manual-acceptance-smoke storybook-interaction-pending-only storybook-interaction-smoke storybook-requirement-gate\n",
            )
            write_text(
                root / "scripts/storybook_interaction_pending_only.py",
                "# fixture\n",
            )
            write_text(
                root / "scripts/test_storybook_interaction_pending_only.py",
                "# fixture\n",
            )
            write_text(
                root / "scripts/storybook_manual_acceptance_final_gate.py",
                "# fixture\n",
            )
            write_text(
                root / "scripts/test_storybook_manual_acceptance_final_gate.py",
                "# fixture\n",
            )
            write_text(
                root / "scripts/storybook_manual_acceptance_metadata.py",
                "# fixture\n",
            )

            failures = KucGuardrails(root).storybook_regression_recipe_failures()

            self.assertEqual([], failures)
