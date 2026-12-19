import tempfile
import unittest
from pathlib import Path
from kuc_workspace_tab_guardrails import WorkspaceTabGuardrails
from .fixtures import write_text


class TabOrderTest(unittest.TestCase):
    def test_accepts_workspace_tab_visual_order_action_guard_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            base = (
                root
                / "crates/katana-ui-core/src/molecule/structured/workspace_tab_bar"
            )
            write_text(
                base / "ordering.rs",
                "use super::options::{WorkspaceTab, WorkspaceTabGroup};\n"
                "fn ordered_tabs(tabs: &[WorkspaceTab], groups: &[WorkspaceTabGroup]) {\n"
                "    push_pinned_tabs();\n"
                "    push_group_tabs();\n"
                "    push_unknown_group_tabs();\n"
                "    tabs.iter().filter(|tab| !tab.pinned && tab.group_id.is_none());\n"
                "}\n"
                "fn push_pinned_tabs() { tabs.iter().filter(|tab| tab.pinned); }\n"
                "fn push_group_tabs(tabs: &[WorkspaceTab], groups: &[WorkspaceTabGroup]) {\n"
                "    for group in groups {}\n"
                "    tabs.iter().filter(|tab| tab.group_id.as_ref() == Some(&group.id));\n"
                "}\n"
                "fn push_unknown_group_tabs() {}\n",
            )
            write_text(
                base / "bulk_close.rs",
                "use super::ordering::ordered_tabs;\n"
                "fn close_tabs_to_right() {}\n"
                "fn close_tabs_to_left() {}\n"
                "fn visual_tab_ids(&self) -> Vec<WorkspaceTabId> {\n"
                "    ordered_tabs(&self.options.tabs, &self.options.groups);\n"
                "}\n"
            )
            write_text(
                base / "actions.rs",
                "let grouped_without_dragged = 0;\n"
                "let grouped_start = 0;\n"
                "let ungrouped_start = 0;\n"
                "if dragged.pinned {}\n"
                "if dragged.group_id.is_some() {}\n"
                "MoveGroup { group_id: WorkspaceTabGroupId, to_index: usize }\n"
                "SetGroupColor { group_id: WorkspaceTabGroupId, color: String }\n"
                "Ungroup { group_id: WorkspaceTabGroupId }\n"
                "CloseGroup { group_id: WorkspaceTabGroupId }\n",
            )
            write_text(
                base / "bar.rs",
                "WorkspaceTabBarAction::MoveGroup => self.move_group(group_id, to_index)\n"
                "WorkspaceTabBarAction::SetGroupColor => self.set_group_color(group_id, color)\n"
                "WorkspaceTabBarAction::Ungroup => self.ungroup(group_id)\n"
                "WorkspaceTabBarAction::CloseGroup => self.close_group(group_id)\n",
            )
            write_text(
                base / "context_commands.rs",
                "pub fn move_group_action() { WorkspaceTabBarAction::MoveGroup; }\n"
                "pub fn set_group_color_action() { WorkspaceTabBarAction::SetGroupColor; }\n"
                "fn commands() { WorkspaceTabBarAction::Ungroup; WorkspaceTabBarAction::CloseGroup; }\n",
            )
            write_text(
                base / "events.rs",
                "GroupReordered\ncloseable_tab_group_reordered\n"
                "GroupColorChanged\ncloseable_tab_group_color_changed\n"
                "GroupRemoved\ncloseable_tab_group_removed\n",
            )
            write_text(
                base / "group_mutations.rs",
                "fn move_group() { WorkspaceTabBarEvent::GroupReordered; }\n"
                "fn set_group_color() { WorkspaceTabBarEvent::GroupColorChanged; }\n"
                "fn ungroup() { WorkspaceTabBarEvent::GroupRemoved; }\n"
                "fn close_group() { WorkspaceTabBarEvent::GroupRemoved; }\n",
            )
            write_text(
                base / "tests/state_action_contract.rs",
                "fn pinned_tabs_are_before_grouped_tabs_and_bulk_close_uses_that_visual_order() {\n"
                "    WorkspaceTabBarAction::CloseToLeft;\n"
                "}\n"
                "fn visual_tabs_keep_pinned_before_declared_group_order() {}\n"
                "fn close_to_right_after_pin_uses_pinned_before_group_visual_order() {}\n"
                "fn pinning_grouped_tab_removes_group_membership_and_moves_to_fixed_region() {\n"
                "    WorkspaceTabBarEvent::TabGroupChanged;\n"
                "}\n"
                "fn move_to_group_rejects_pinned_and_ungroupable_tabs() {}\n"
                "fn closed_tab_history_restores_last_closed_tab_through_typed_action() {\n"
                "    WorkspaceTabBarAction::RestoreClosedTab;\n"
                "    WorkspaceTabBarEvent::TabRestored;\n"
                "}\n"
                "fn drop_rules_keep_grouped_prefix_and_pinned_region_distinct() {\n"
                "    WorkspaceTabDropRules::can_accept();\n"
                "}\n"
                "fn move_group_reorders_declared_groups_and_visual_tabs() {\n"
                "    WorkspaceTabBarAction::MoveGroup;\n"
                "    WorkspaceTabBarEvent::GroupReordered;\n"
                "}\n"
                "fn move_group_clamps_out_of_range_target_index_to_last_declared_group() {}\n"
                "fn group_color_ungroup_and_close_group_emit_typed_events() {\n"
                "    WorkspaceTabBarAction::SetGroupColor;\n"
                "    WorkspaceTabBarAction::Ungroup;\n"
                "    WorkspaceTabBarAction::CloseGroup;\n"
                "    WorkspaceTabBarEvent::GroupColorChanged;\n"
                "    WorkspaceTabBarEvent::GroupRemoved;\n"
                "}\n",
            )
            write_text(
                base / "tests/api_contract.rs",
                "fn all_tab_context_command_ids_round_trip_to_public_actions() {\n"
                "    WorkspaceTabContextCommand::from_id(command.id());\n"
                "    WorkspaceTabContextCommand::CloseToLeft;\n"
                "    WorkspaceTabContextCommand::RestoreClosed;\n"
                "    WorkspaceTabContextCommand::Unpin;\n"
                "    WorkspaceTabContextCommand::MoveToNewGroup;\n"
                "    WorkspaceTabContextCommand::MoveToGroup;\n"
                "}\n",
            )
            storybook = root / "crates/katana-ui-core-storybook/src/visual"
            write_text(
                storybook / "screen_state_tabs_group_context.rs",
                "fn move_group_from_context() {\n"
                "    CloseableTabGroupContextCommand::move_group_action();\n"
                "}\n"
                "fn set_group_color_from_context() {\n"
                "    CloseableTabGroupContextCommand::set_group_color_action();\n"
                "}\n"
                "fn ungroup_from_context() { CloseableTabGroupContextCommand::Ungroup; }\n"
                "fn close_group_from_context() { CloseableTabGroupContextCommand::Close; }\n",
            )
            write_text(
                storybook / "visual_interaction_tabs_group_move_tests.rs",
                "fn tabs_group_header_context_menu_move_reorders_groups_through_core_action() {\n"
                "    closeable_tab_group_reordered;\n"
                "    target_index=1;\n"
                "}\n"
                "fn tabs_group_header_context_menu_move_wraps_last_group_to_first_through_core_action() {\n"
                "    target_index=0;\n"
                "}\n",
            )
            write_text(
                storybook / "visual_interaction_tabs_context_group_tests.rs",
                "fn tabs_group_header_context_menu_applies_color_ungroup_and_close() {\n"
                "    closeable_tab_group_color_changed;\n"
                "    closeable_tab_group_removed;\n"
                "}\n",
            )
            write_text(
                storybook / "visual_interaction_closeable_tab_strip_group_context_tests.rs",
                "fn closeable_tab_strip_group_header_context_menu_moves_ungroups_and_uses_rendered_item_ids() {\n"
                "    items[1];\n"
                "    id = \"rename\";\n"
                "    GROUP_MOVE_INDEX;\n"
                "    GROUP_UNGROUP_INDEX;\n"
                "    closeable_tab_group_reordered;\n"
                "    closeable_tab_group_removed;\n"
                "}\n",
            )

            failures = WorkspaceTabGuardrails(root).failures()

            self.assertEqual([], failures)
