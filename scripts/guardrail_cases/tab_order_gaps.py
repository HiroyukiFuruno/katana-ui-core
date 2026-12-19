import tempfile
import unittest
from pathlib import Path
from kuc_workspace_tab_guardrails import WorkspaceTabGuardrails
from .fixtures import write_text


class TabOrderGapsTest(unittest.TestCase):
    def test_rejects_workspace_tab_visual_order_action_guard_gap(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            base = (
                root
                / "crates/katana-ui-core/src/molecule/structured/workspace_tab_bar"
            )
            write_text(
                base / "ordering.rs",
                "tabs.iter()\n"
                "    .filter(|tab| tab.pinned)\n"
                "    .chain(tabs.iter().filter(|tab| !tab.pinned && tab.group_id.is_some()))\n"
                "    .chain(tabs.iter().filter(|tab| !tab.pinned && tab.group_id.is_none()))\n",
            )
            write_text(
                base / "bulk_close.rs",
                "fn close_tabs_to_right() {}\nfn close_tabs_to_left() {}\n",
            )
            write_text(base / "actions.rs", "if dragged.pinned {}\n")
            write_text(
                base / "tests/state_action_contract.rs",
                "fn old_visual_order_test() {}\n",
            )

            failures = WorkspaceTabGuardrails(root).failures()

            self.assertTrue(
                any("workspace tab visual order missing" in it for it in failures),
                failures,
            )
            self.assertTrue(
                any("bulk close must use the shared visual tab order" in it for it in failures),
                failures,
            )
            self.assertTrue(
                any("drop rules must keep grouped" in it for it in failures),
                failures,
            )
            self.assertTrue(
                any("state/action tests must cover visual order" in it for it in failures),
                failures,
            )
            self.assertTrue(
                any("typed group actions" in it for it in failures),
                failures,
            )
