import tempfile
import unittest
from pathlib import Path
from kuc_guardrails import KucGuardrails
from .fixtures import write_storybook_live_component_contract, write_text


class TabIconsTest(unittest.TestCase):
    def test_rejects_storybook_tabs_without_core_action_bridge(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_storybook_live_component_contract(root)
            write_text(
                root / "crates/katana-ui-core-storybook/src/visual/screen_state_tabs.rs",
                "struct TabsScreenState;\n",
            )

            failures = KucGuardrails(root).storybook_live_component_contract_failures()

            self.assertEqual(1, len(failures))
            self.assertIn("CloseableTabStrip actions", failures[0])

    def test_accepts_storybook_tabs_core_action_bridge(self) -> None:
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

            failures = KucGuardrails(root).storybook_live_component_contract_failures()

            self.assertEqual([], failures)

    def test_rejects_storybook_tabs_without_direct_pin_icon_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_storybook_live_component_contract(root)
            write_text(
                root / "crates/katana-ui-core-storybook/src/visual/screen_state_tabs.rs",
                "struct TabsScreenState;\n"
                "CloseableTabStripAction::UnpinTab\n",
            )
            write_text(
                root / "crates/katana-ui-core-storybook/src/visual/screen_state_tabs_core.rs",
                "CloseableTabStripAction CloseableTabStripEvent "
                "apply_core_tab_action apply_core_tab_action_confirming_dirty "
                "CloseableTabStripEvent::name\n",
            )
            write_text(
                root / "crates/katana-ui-core-storybook/src/visual/dedicated_tabs.rs",
                "fn tabs() {}\n",
            )

            failures = KucGuardrails(root).storybook_live_component_contract_failures()

            self.assertTrue(
                any("direct pin icon contract" in failure for failure in failures),
                failures,
            )

    def test_accepts_storybook_tabs_direct_pin_icon_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_storybook_live_component_contract(root)
            write_text(
                root / "crates/katana-ui-core-storybook/src/visual/screen_state_tabs.rs",
                "fn unpin_tab_by_icon() { CloseableTabStripAction::UnpinTab; "
                "tab_pin_icon_unpin direct-icon }\n",
            )
            write_text(
                root / "crates/katana-ui-core-storybook/src/visual/screen_state_tabs_core.rs",
                "CloseableTabStripAction CloseableTabStripEvent "
                "apply_core_tab_action apply_core_tab_action_confirming_dirty "
                "CloseableTabStripEvent::name\n",
            )
            write_text(
                root / "crates/katana-ui-core-storybook/src/visual/dedicated_tabs.rs",
                "fn pin_icon_hit_at() {}\nfn pin_icon_rect_for_test() {}\n",
            )
            write_text(
                root / "crates/katana-ui-core-storybook/src/visual/dedicated_tabs_layout.rs",
                "fn pin_icon_hit_at() {}\n",
            )
            write_text(
                root
                / "crates/katana-ui-core-storybook/src/visual/screen_state_tabs_bridge.rs",
                "fn register_tabs_pin_icon_unpin() {}\n",
            )
            write_text(
                root
                / "crates/katana-ui-core-storybook/src/visual/window_interaction/button_operation.rs",
                "enum StorybookButtonOperation { TabsPinIcon }\n",
            )
            write_text(
                root
                / "crates/katana-ui-core-storybook/src/visual/visual_interaction_tabs_tests.rs",
                "fn tabs_pinned_icon_click_directly_unpins_tab() {}\n",
            )

            failures = KucGuardrails(root).storybook_live_component_contract_failures()

            self.assertEqual([], failures)
