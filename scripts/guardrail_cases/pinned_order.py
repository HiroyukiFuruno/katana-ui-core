import tempfile
import unittest
from pathlib import Path
from kuc_guardrails import KucGuardrails
from .fixtures import write_storybook_live_component_contract, write_text


class PinnedOrderTest(unittest.TestCase):
    def test_rejects_storybook_tabs_pinned_after_group_layout_order(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_storybook_live_component_contract(root)
            write_text(
                root / "crates/katana-ui-core-storybook/src/visual/dedicated_tabs_layout.rs",
                "fn layout_items() {\n"
                "    push_grouped_tabs(&mut items);\n"
                "    push_pinned_tabs(&mut items);\n"
                "}\n",
            )
            write_text(
                root
                / "crates/katana-ui-core/src/molecule/structured/workspace_tab_bar/bar.rs",
                "fn append_workspace_tab_children() {\n"
                "    for group in &options.groups {}\n"
                "    for tab in options.tabs.iter().filter(|tab| tab.pinned) {}\n"
                "}\n",
            )

            failures = KucGuardrails(root).storybook_live_component_contract_failures()

            self.assertTrue(
                any("pinned tabs before group blocks" in failure for failure in failures),
                failures,
            )

    def test_accepts_storybook_tabs_pinned_before_group_layout_order(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_storybook_live_component_contract(root)
            write_text(
                root / "crates/katana-ui-core-storybook/src/visual/dedicated_tabs_layout.rs",
                "fn layout_items() {\n"
                "    push_pinned_tabs(&mut items);\n"
                "    push_grouped_tabs(&mut items);\n"
                "}\n",
            )
            write_text(
                root
                / "crates/katana-ui-core/src/molecule/structured/workspace_tab_bar/bar.rs",
                "fn append_workspace_tab_children() {\n"
                "    for tab in options.tabs.iter().filter(|tab| tab.pinned) {}\n"
                "    for group in &options.groups {}\n"
                "}\n",
            )
            write_text(
                root
                / "crates/katana-ui-core-storybook/src/visual/visual_interaction_tabs_tests.rs",
                "fn tabs_pinned_tabs_render_before_group_block() {}\n",
            )
            write_text(
                root / "crates/katana-ui-core/tests/closeable_tab_strip_rendering_contract.rs",
                "fn closeable_tab_strip_renders_pinned_tabs_before_group_blocks() {}\n",
            )

            failures = KucGuardrails(root).storybook_live_component_contract_failures()

            self.assertEqual([], failures)

    def test_rejects_closeable_tab_strip_without_live_core_bridge(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_storybook_live_component_contract(root)
            write_text(
                root
                / "crates/katana-ui-core-storybook/src/visual/dedicated_closeable_tab_strip.rs",
                "fn closeable_tab_strip() {}\n",
            )

            failures = KucGuardrails(root).storybook_live_component_contract_failures()

            self.assertTrue(
                any("closeable-tab-strip live core bridge" in failure for failure in failures),
                failures,
            )

    def test_accepts_closeable_tab_strip_live_core_bridge(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_storybook_live_component_contract(root)
            base = root / "crates/katana-ui-core-storybook/src/visual"
            write_text(
                base / "dedicated_closeable_tab_strip.rs",
                "fn context_menu_command_at() {}\n",
            )
            write_text(
                base / "screen_state_tabs_bridge.rs",
                "fn register_closeable_tab_strip_select() {\n"
                "    CloseableTabStripAction::SelectTab;\n"
                "}\n",
            )
            write_text(
                base / "window_interaction/button_operation.rs",
                "enum StorybookButtonOperation { CloseableTabStripSelect }\n",
            )
            write_text(
                base / "window_interaction/button_operation/tabs_operation.rs",
                "fn click() { dedicated_closeable_tab_strip::tab_hit_at(); }\n",
            )
            write_text(
                base / "window_interaction/context_click.rs",
                "fn closeable_tab_strip_context_target() {}\n"
                "fn menu() { context_menu_command_at(); }\n",
            )
            write_text(
                base / "visual_interaction_closeable_tab_strip_tests.rs",
                "fn closeable_tab_strip_component_click_selects_real_core_tab() {}\n"
                "fn closeable_tab_strip_context_menu_uses_real_core_commands() {}\n",
            )
            write_text(
                base / "visual_interaction_closeable_tab_strip_context_tests.rs",
                "fn closeable_tab_strip_tab_context_menu_applies_workspace_tab_commands() {\n"
                "    CLOSE_OTHERS_INDEX;\n"
                "    CLOSE_RIGHT_INDEX;\n"
                "    MOVE_TO_GROUP_INDEX;\n"
                "}\n"
                "fn closeable_tab_strip_context_menu_keeps_pinned_tabs_fixed_until_unpinned() {}\n",
            )

            failures = KucGuardrails(root).storybook_live_component_contract_failures()

            self.assertEqual([], failures)
