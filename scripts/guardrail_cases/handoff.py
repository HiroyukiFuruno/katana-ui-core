import tempfile
import unittest
from pathlib import Path
from kuc_guardrails import KucGuardrails
from .fixtures import write_text


class HandoffTest(unittest.TestCase):
    def test_rejects_ambiguous_storybook_next_change_completion_scope(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "scripts/next-storybook-page-change.py",
                "print({'complete': True})\n",
            )
            write_text(
                root / "scripts/test_next_storybook_page_change.py",
                "def test_returns_none_when_all_complete(): pass\n",
            )

            failures = KucGuardrails(root).storybook_next_change_scope_failures()

            self.assertGreaterEqual(len(failures), 4)
            self.assertTrue(any("completion_scope" in it for it in failures), failures)
            self.assertTrue(any("kuc_dod_complete" in it for it in failures), failures)

    def test_accepts_scoped_storybook_next_change_completion_scope(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "scripts/next-storybook-page-change.py",
                '"completion_scope": "storybook_page_leaf_changes"\n'
                '"complete": kuc_dod_complete\n'
                '"kuc_dod_complete": kuc_dod_complete\n'
                "remaining_handoff_items = self.remaining_handoff_items()\n"
                "kuc_dod_complete = not remaining_handoff_items\n"
                "manual_acceptance_queue(manifest)\n"
                '"pending_reason": "manual_acceptance_pending"\n'
                '"next_manual_acceptance_page": next_page\n'
                '"pending_manual_acceptance_pages": pending_pages\n'
                "audit remaining P0/P1 handoff items\n",
            )
            write_text(
                root / "scripts/test_next_storybook_page_change.py",
                "def test_complete_payload_is_false_when_leaf_queue_is_done_but_kuc_dod_has_handoff_items():\n"
                "    self.assertEqual(\"storybook_page_leaf_changes\", payload[\"completion_scope\"])\n"
                "    self.assertFalse(payload[\"kuc_dod_complete\"])\n"
                "    self.assertFalse(payload[\"complete\"])\n"
                "def test_complete_payload_is_true_only_when_leaf_queue_and_kuc_dod_are_done():\n"
                "    self.assertTrue(payload[\"kuc_dod_complete\"])\n"
                "def test_payload_names_next_manual_acceptance_page_when_leaf_queue_is_done():\n"
                "    payload[\"next_manual_acceptance_page\"]\n"
                "    payload[\"next_command\"]\n"
                "    remaining_handoff_items\n",
            )

            failures = KucGuardrails(root).storybook_next_change_scope_failures()

            self.assertEqual([], failures)

    def test_rejects_missing_kuc_remaining_work_handoff(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)

            failures = KucGuardrails(root).storybook_remaining_handoff_failures()

            self.assertEqual(
                [
                    "docs/reviews/*kuc-remaining-work-handoff.md: KUC remaining work handoff is missing"
                ],
                failures,
            )

    def test_accepts_kuc_remaining_work_handoff_with_manual_pending_items(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "docs/reviews/2026-06-14-kuc-remaining-work-handoff.md",
                "## P0\n"
                "- [ ] P0-1 text manual acceptance: manual_acceptance_pending "
                "text_drag_selection text_keyboard_copy text_zero_distance_drag_no_selection "
                "until audit_status=verified is allowed by the user.\n"
                "- [ ] P0-2 progress-bar manual acceptance: manual_acceptance_pending "
                "with progress_timed_tick progress_timed_cycle progress_indeterminate_segment_motion evidence.\n"
                "## P1\n"
                "- [ ] P1-1 final storybook-interaction-smoke\n",
            )

            failures = KucGuardrails(root).storybook_remaining_handoff_failures()

            self.assertEqual([], failures)

    def test_rejects_handoff_missing_manifest_manual_pending_page(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "docs/storybook-77ui-interaction-manifest.json",
                "{"
                '"ui":['
                '{"page":"text","gaps":["manual_acceptance_pending: user confirmation"]},'
                '{"page":"progress-bar","gaps":["manual_acceptance_pending: user confirmation"]}'
                "]"
                "}\n",
            )
            write_text(
                root / "docs/reviews/2026-06-14-kuc-remaining-work-handoff.md",
                "## P0\n"
                "- [ ] P0-1 progress-bar manual acceptance: manual_acceptance_pending "
                "with progress_indeterminate_segment_motion evidence until audit_status=verified.\n"
                "## P1\n"
                "- [ ] P1-1 final storybook-interaction-smoke\n",
            )

            failures = KucGuardrails(root).storybook_remaining_handoff_failures()

            self.assertIn(
                "docs/reviews/2026-06-14-kuc-remaining-work-handoff.md: manual pending page `text` missing from remaining work handoff",
                failures,
            )

    def test_accepts_handoff_matching_manifest_manual_pending_pages(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "docs/storybook-77ui-interaction-manifest.json",
                "{"
                '"ui":['
                '{"page":"text","gaps":["manual_acceptance_pending: user confirmation"]},'
                '{"page":"progress-bar","gaps":["manual_acceptance_pending: user confirmation"]}'
                "]"
                "}\n",
            )
            write_text(
                root / "docs/reviews/2026-06-14-kuc-remaining-work-handoff.md",
                "## P0\n"
                "- [ ] P0-1 text manual acceptance: manual_acceptance_pending "
                "text_drag_selection text_keyboard_copy text_zero_distance_drag_no_selection "
                "until audit_status=verified is allowed by the user.\n"
                "- [ ] P0-2 progress-bar manual acceptance: manual_acceptance_pending "
                "with progress_timed_tick progress_timed_cycle progress_indeterminate_segment_motion evidence.\n"
                "## P1\n"
                "- [ ] P1-1 final storybook-interaction-smoke\n",
            )

            failures = KucGuardrails(root).storybook_remaining_handoff_failures()

            self.assertEqual([], failures)
