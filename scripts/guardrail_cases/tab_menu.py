import tempfile
import unittest
from pathlib import Path
from kuc_workspace_tab_guardrails import WorkspaceTabGuardrails
from .fixtures import write_text


class TabMenuTest(unittest.TestCase):
    def test_rejects_storybook_tabs_context_menu_item_id_drift_gap(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            base = root / "crates/katana-ui-core-storybook/src/visual"
            write_text(
                base / "screen_state_tabs_context_menu_types.rs",
                "fn for_tab() { CloseableTabContextMenu::tab_commands(); }\n",
            )
            write_text(
                base / "dedicated_tabs_context_menu.rs",
                "fn command_at() { menu.commands.get(index); }\n",
            )
            write_text(
                base / "visual_interaction_tabs_context_tests.rs",
                "fn tabs_context_menu_commands_apply_close_pin_and_group_actions() {}\n",
            )
            write_text(
                base / "visual_interaction_closeable_tab_strip_context_tests.rs",
                "fn closeable_tab_strip_tab_context_menu_applies_workspace_tab_commands() {}\n",
            )
            write_text(
                base / "visual_interaction_closeable_tab_strip_context_no_group_tests.rs",
                "fn closeable_tab_strip_context_menu_without_existing_groups_uses_direct_new_group_action() {}\n",
            )

            failures = WorkspaceTabGuardrails(root).failures()

            self.assertTrue(any("rendered item ids" in it for it in failures))
            self.assertTrue(any("parallel command index" in it for it in failures))

    def test_accepts_storybook_tabs_context_menu_item_id_bridge(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            base = root / "crates/katana-ui-core-storybook/src/visual"
            write_text(
                base / "screen_state_tabs_context_menu_types.rs",
                "fn from_item_id() {\n"
                "    CloseableTabContextCommand::from_id();\n"
                "    CloseableTabGroupContextCommand::from_id();\n"
                "    move_to_group_id_from_item_id();\n"
                "    MoveToExistingGroup;\n"
                "    to_context_menu_items();\n"
                "    group_submenu_item();\n"
                "    Self::NewGroup.id();\n"
                "}\n",
            )
            write_text(
                base / "dedicated_tabs_context_menu.rs",
                "fn command_at() {\n"
                "    items.get(index);\n"
                "    TabsContextMenuCommand::from_item_id();\n"
                "    visible_items(menu);\n"
                "    push_visible_item();\n"
                "}\n",
            )
            write_text(
                base / "visual_interaction_tabs_context_tests.rs",
                "fn tabs_context_menu_click_uses_rendered_item_id_not_parallel_index() {\n"
                "    items[0].id = \"pin\";\n"
                "}\n"
                "fn tabs_context_menu_restores_last_closed_tab_through_core_action() {\n"
                "    RESTORE_CLOSED_INDEX;\n"
                "    closeable_tab_restored;\n"
                "}\n"
                "fn tabs_context_menu_moves_to_selected_existing_group_not_fixed_default() {\n"
                "    move-to-group:docs;\n"
                "    \"Review\";\n"
                "    \"グループに追加\";\n"
                "}\n"
                "fn tabs_context_menu_without_existing_groups_uses_direct_new_group_action() {\n"
                "    \"新しいグループを作成\";\n"
                "}\n"
                "fn pinned_tab_menu_hides_group_commands() {\n"
                "    !pinned_labels.contains(&\"新しいグループを作成\");\n"
                "}\n"
                "fn tabs_context_menu_hides_group_commands_for_ungroupable_tab() {\n"
                "    scratch.groupable = false;\n"
                "}\n",
            )
            write_text(
                base / "visual_interaction_tabs_context_group_tests.rs",
                "fn tabs_group_header_context_menu_toggles_collapse_through_core_action() {\n"
                "    items[1];\n"
                "    id = \"rename\";\n"
                "    group_context_rename;\n"
                "}\n",
            )
            write_text(
                base / "visual_interaction_closeable_tab_strip_context_tests.rs",
                "fn closeable_tab_strip_context_menu_click_uses_rendered_item_id() {\n"
                "    items[0].id = \"pin\";\n"
                "    closeable_tab_pin_changed;\n"
                "}\n"
                "fn closeable_tab_strip_context_menu_restores_last_closed_tab() {\n"
                "    closeable_tab_restored;\n"
                "}\n"
                "fn closeable_tab_strip_context_menu_moves_to_selected_existing_group() {\n"
                "    \"Review\";\n"
                "    \"グループに追加\";\n"
                "}\n"
                "fn closeable_pinned_tab_menu_hides_group_commands() {\n"
                "    !pinned_labels.contains(&\"新しいグループを作成\");\n"
                "}\n"
                "fn closeable_tab_strip_context_menu_hides_group_commands_for_ungroupable_tab() {\n"
                "    scratch.groupable = false;\n"
                "}\n",
            )
            write_text(
                base / "visual_interaction_closeable_tab_strip_context_no_group_tests.rs",
                "fn closeable_tab_strip_context_menu_without_existing_groups_uses_direct_new_group_action() {\n"
                "    \"新しいグループを作成\";\n"
                "    !labels.contains(&\"グループに追加\");\n"
                "    tab_context_new_group;\n"
                "    closeable_tab_group_changed;\n"
                "    context-group;\n"
                "}\n",
            )

            failures = WorkspaceTabGuardrails(root).failures()

            self.assertEqual([], failures)
