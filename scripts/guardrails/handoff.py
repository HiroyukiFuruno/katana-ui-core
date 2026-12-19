import json
from pathlib import Path


class HandoffChecks:
    def storybook_next_change_scope_failures(self) -> list[str]:
        script = self.root / "scripts/next-storybook-page-change.py"
        test = self.root / "scripts/test_next_storybook_page_change.py"
        required_sources = (
            (
                script,
                (
                    '"completion_scope": "storybook_page_leaf_changes"',
                    '"complete": kuc_dod_complete',
                    '"kuc_dod_complete": kuc_dod_complete',
                    "remaining_handoff_items = self.remaining_handoff_items()",
                    "kuc_dod_complete = not remaining_handoff_items",
                    "manual_acceptance_queue(manifest)",
                    '"pending_reason": "manual_acceptance_pending"',
                    '"next_manual_acceptance_page": next_page',
                    '"pending_manual_acceptance_pages": pending_pages',
                    "audit remaining P0/P1 handoff items",
                ),
            ),
            (
                test,
                (
                    "test_complete_payload_is_false_when_leaf_queue_is_done_but_kuc_dod_has_handoff_items",
                    "test_complete_payload_is_true_only_when_leaf_queue_and_kuc_dod_are_done",
                    "self.assertEqual(\"storybook_page_leaf_changes\", payload[\"completion_scope\"])",
                    "self.assertFalse(payload[\"kuc_dod_complete\"])",
                    "self.assertFalse(payload[\"complete\"])",
                    "self.assertTrue(payload[\"kuc_dod_complete\"])",
                    "test_payload_names_next_manual_acceptance_page_when_leaf_queue_is_done",
                    "payload[\"next_manual_acceptance_page\"]",
                    "payload[\"next_command\"]",
                    "remaining_handoff_items",
                ),
            ),
        )
        failures: list[str] = []
        for path, tokens in required_sources:
            if not path.exists():
                failures.append(f"{self.relative(path)}: Storybook next-change scope guard is missing")
                continue
            source = self.read(path)
            failures.extend(
                f"{self.relative(path)}: Storybook next-change scope guard missing token: {token}"
                for token in tokens
                if token not in source
            )
        return failures

    def storybook_remaining_handoff_failures(self) -> list[str]:
        candidates = sorted((self.root / "docs/reviews").glob("*kuc-remaining-work-handoff.md"))
        if not candidates:
            return ["docs/reviews/*kuc-remaining-work-handoff.md: KUC remaining work handoff is missing"]
        handoff = candidates[-1]
        source = self.read(handoff)
        required_tokens = (
            "P0",
            "P1",
            "manual_acceptance_pending",
            "text manual acceptance",
            "text_drag_selection",
            "text_keyboard_copy",
            "text_zero_distance_drag_no_selection",
            "progress-bar manual acceptance",
            "progress_timed_tick",
            "progress_timed_cycle",
            "progress_indeterminate_segment_motion",
            "storybook-interaction-smoke",
            "audit_status=verified",
        )
        failures = [
            f"{self.relative(handoff)}: remaining work handoff missing token `{token}`"
            for token in required_tokens
            if token not in source
        ]
        failures.extend(self.storybook_remaining_handoff_manifest_sync_failures(handoff, source))
        return failures

    def storybook_remaining_handoff_manifest_sync_failures(
        self,
        handoff: Path,
        handoff_source: str,
    ) -> list[str]:
        manifest = self.root / "docs/storybook-77ui-interaction-manifest.json"
        if not manifest.exists():
            return []
        payload = json.loads(self.read(manifest))
        entries = payload.get("ui", [])
        if not isinstance(entries, list):
            return []
        pending_pages = []
        for entry in entries:
            if not isinstance(entry, dict):
                continue
            page = entry.get("page")
            gaps = entry.get("gaps", [])
            if not isinstance(page, str) or not isinstance(gaps, list):
                continue
            if any("manual_acceptance_pending" in gap for gap in gaps if isinstance(gap, str)):
                pending_pages.append(page)
        return [
            f"{self.relative(handoff)}: manual pending page `{page}` missing from remaining work handoff"
            for page in pending_pages
            if page not in handoff_source
        ]
