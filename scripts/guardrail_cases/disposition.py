import tempfile
import unittest
from pathlib import Path
from kuc_guardrails import KucGuardrails
from .fixtures import write_text


class DispositionTest(unittest.TestCase):
    def test_rejects_missing_p2_disposition_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)

            failures = KucGuardrails(root).p2_disposition_failures()

            self.assertEqual(2, len(failures))
            self.assertIn("template is missing", failures[0])
            self.assertIn("ledger is missing", failures[1])

    def test_rejects_incomplete_p2_disposition_ledger(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "docs/reviews/p2-disposition-template.md",
                "# P2 disposition comment template\n"
                "## Classification\nfix migrate no-action\n"
                "Reproduction Impact Acceptance criteria Owner repository Dependency "
                "Original review thread Evidence\n",
            )
            write_text(
                root / "docs/issue-work-batch.md",
                "## P2 disposition ledger\n"
                "| issue | disposition | reproduction | impact | acceptance | owner repository | "
                "dependency | original review thread | evidence |\n"
                "|---|---|---|---|---|---|---|---|---|\n"
                "| #1 | pending | - | - | - | - | - | https://github.com/a/b/pull/1 | - |\n"
                "P1は必須。\n",
            )

            failures = KucGuardrails(root).p2_disposition_failures()

            self.assertTrue(any("invalid P2 disposition" in failure for failure in failures))
            self.assertTrue(any("missing reproduction" in failure for failure in failures))

    def test_accepts_complete_p2_disposition_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "docs/reviews/p2-disposition-template.md",
                "# P2 disposition comment template\n"
                "## Classification\nfix migrate no-action\n"
                "Reproduction Impact Acceptance criteria Owner repository Dependency "
                "Original review thread Evidence\n",
            )
            write_text(
                root / "docs/issue-work-batch.md",
                "## P2 disposition ledger\n"
                "| issue | disposition | reproduction | impact | acceptance | owner repository | "
                "dependency | original review thread | evidence |\n"
                "|---|---|---|---|---|---|---|---|---|\n"
                "| #1 | migrate | steps | impact | tests | repo | none | "
                "https://github.com/a/b/pull/1#discussion_r1 | proof |\n"
                "P1は必須。\n",
            )

            self.assertEqual([], KucGuardrails(root).p2_disposition_failures())
