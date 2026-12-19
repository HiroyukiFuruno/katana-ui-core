import tempfile
import unittest
from pathlib import Path
from kuc_guardrails import KucGuardrails
from .fixtures import write_storybook_live_component_contract, write_text


class TabContextTest(unittest.TestCase):
    def test_rejects_storybook_tabs_context_menu_without_core_context_menu_bridge(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_storybook_live_component_contract(root)
            write_text(
                root / "crates/katana-ui-core-storybook/src/visual/screen_state_tabs.rs",
                "struct TabsScreenState;\n",
            )
            write_text(
                root / "crates/katana-ui-core-storybook/src/visual/screen_state_tabs_core.rs",
                "CloseableTabStripAction CloseableTabStripEvent "
                "apply_core_tab_action apply_core_tab_action_confirming_dirty "
                "CloseableTabStripEvent::name\n",
            )
            write_text(
                root / "crates/katana-ui-core-storybook/src/visual/screen_state_tabs_context.rs",
                "struct ContextMenu;\n",
            )

            failures = KucGuardrails(root).storybook_live_component_contract_failures()

            self.assertEqual(8, len(failures))
            self.assertIn("context menu bridge", failures[0])

    def test_accepts_storybook_tabs_context_menu_core_bridge(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_storybook_live_component_contract(root)
            write_text(
                root / "crates/katana-ui-core-storybook/src/visual/screen_state_tabs.rs",
                "struct TabsScreenState;\n",
            )
            write_text(
                root / "crates/katana-ui-core-storybook/src/visual/screen_state_tabs_core.rs",
                "CloseableTabStripAction CloseableTabStripEvent "
                "apply_core_tab_action apply_core_tab_action_confirming_dirty "
                "CloseableTabStripEvent::name\n",
            )
            write_text(
                root / "crates/katana-ui-core-storybook/src/visual/screen_state_tabs_context.rs",
                "CloseableTabContextMenu::menu ContextMenuAnchor::Pointer "
                "context_node.props().context_menu.items "
                "CloseableTabContextCommand::from_id "
                "CloseableTabGroupContextCommand::from_id "
                "from_item_id "
                "TabsContextMenuCommand::for_group open_context_menu_for_group\n",
            )

            failures = KucGuardrails(root).storybook_live_component_contract_failures()

            self.assertEqual([], failures)
