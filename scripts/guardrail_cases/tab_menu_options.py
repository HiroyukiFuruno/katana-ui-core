import tempfile
import unittest
from pathlib import Path
from kuc_workspace_tab_guardrails import WorkspaceTabGuardrails
from .fixtures import write_text


class TabMenuOptionsTest(unittest.TestCase):
    def test_accepts_storybook_tabs_order_options_and_instance_guards(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            base = root / "crates/katana-ui-core-storybook/src/visual"
            core = root / "crates/katana-ui-core/src/molecule/structured/workspace_tab_bar"
            write_text(
                core / "scroll.rs",
                "impl WorkspaceTabScrollPlanner {\n"
                "    pub fn follow_active() {}\n"
                "}\n",
            )
            write_text(
                core / "tests/overflow_contract.rs",
                "fn scroll_planner_follows_active_tab_when_external_selection_moves_right() {\n"
                "    WorkspaceTabScrollPlanner::follow_active();\n"
                "}\n"
                "fn scroll_planner_follows_active_tab_when_external_selection_moves_left() {}\n",
            )
            write_text(
                base / "dedicated_tabs.rs",
                "fn layout_item_ids_for_test() { format!(\"group:{}\", group.id); }\n",
            )
            write_text(
                base / "dedicated_closeable_tab_strip.rs",
                "fn scroll_x_for_test() {}\n"
                "fn strip_rect_for_test() {}\n",
            )
            write_text(
                base / "dedicated_tabs_scroll.rs",
                "fn measured_item_ids_for_test() { measured_items(state); }\n",
            )
            write_text(
                base / "visual_interaction_tabs_order_tests.rs",
                "fn tabs_storybook_layout_order_matches_core_visual_order_for_declared_unknown_pinned_ungrouped() {\n"
                "    core_visual_tab_ids(); dedicated_tabs::tab_ids_for_test();\n"
                "}\n",
            )
            write_text(
                base / "visual_interaction_tabs_scroll_tests.rs",
                "fn tabs_scroll_measured_order_matches_render_layout_order() {\n"
                "    layout_item_ids_for_test(); measured_item_ids_for_test();\n"
                "}\n"
                "fn tabs_active_follow_preset_scrolls_current_tab_into_strip() {}\n",
            )
            write_text(
                base / "visual_interaction_closeable_tab_strip_scroll_tests.rs",
                "fn closeable_tab_strip_active_follow_preset_scrolls_current_tab_into_strip() {\n"
                "    dedicated_closeable_tab_strip::scroll_x_for_test();\n"
                "    dedicated_closeable_tab_strip::strip_rect_for_test();\n"
                "}\n",
            )
            write_text(
                base / "visual_interaction_tabs_options_tests.rs",
                "fn tabs_inspector_options_mutate_tab_model_state() {\n"
                "    tabs.overflow_width; overflow_trigger_width;\n"
                "    tabs.group_auto_expand; collapsed_group_auto_expand_ms;\n"
                "    tabs.count=6 active=notes.md;\n"
                "    tabs.pinned=true left-fixed;\n"
                "    tabs.group=Docs;\n"
                "    tabs.overflow=menu;\n"
                "    tabs.active_scroll=follow;\n"
                "    assert_tabs_option_event;\n"
                "    state.screen_state.last_action;\n"
                "    state.screen_state.last_event;\n"
                "    starts_with(\"closeable_tab\");\n"
                "}\n",
            )
            write_text(
                base / "visual_interaction_tabs_state_tests.rs",
                "fn tabs_window_interaction_keeps_instance_state_isolated() {}\n",
            )
            write_text(
                base / "screen_state_tabs_bridge.rs",
                "fn setting() {\n"
                "    option.setting != \"active_tab_id\";\n"
                "    CloseableTabStripAction::SelectTab;\n"
                "    tabs.active_scroll;\n"
                "}\n",
            )

            failures = WorkspaceTabGuardrails(root).failures()

            self.assertEqual([], failures)
