from pathlib import Path


class OrderingFailuresMethods:
    def ordering_failures(self, path: Path) -> list[str]:
        if not path.exists():
            return [f"{self.relative(path)}: workspace tab visual order guard source is missing"]
        source = self.read(path)
        declared_group_token = (
            "push_group_tabs"
            if "push_group_tabs" in source
            else "append_grouped_tabs"
        )
        group_iteration_token = (
            "for group in groups"
            if "for group in groups" in source
            else "for group in root_groups"
        )
        order = (
            ("pinned tabs", "push_pinned_tabs"),
            ("declared group tabs", declared_group_token),
            ("unknown group tabs", "push_unknown_group_tabs"),
            ("ungrouped tabs", "filter(|tab| !tab.pinned && tab.group_id.is_none())"),
        )
        required = (
            "groups: &[WorkspaceTabGroup]",
            group_iteration_token,
            "tab.group_id.as_ref() == Some(&group.id)",
        )
        positions = [(name, source.find(token)) for name, token in order]
        missing = [name for name, position in positions if position < 0]
        missing.extend(token for token in required if token not in source)
        if missing:
            return [
                f"{self.relative(path)}: workspace tab visual order missing {', '.join(missing)}"
            ]
        if not positions[0][1] < positions[1][1] < positions[2][1] < positions[3][1]:
            return [
                f"{self.relative(path)}: workspace tab visual order must be pinned tabs -> declared groups -> unknown groups -> ungrouped tabs"
            ]
        return []

    def bulk_close_failures(self, path: Path) -> list[str]:
        required = (
            "use super::ordering::ordered_tabs;",
            "fn visual_tab_ids(&self) -> Vec<WorkspaceTabId>",
            "ordered_tabs(&self.options.tabs, &self.options.groups)",
            "close_tabs_to_right",
            "close_tabs_to_left",
        )
        return self.missing_token_failures(
            path,
            required,
            "bulk close must use the shared visual tab order",
        )

    def drop_rule_failures(self, path: Path) -> list[str]:
        required = (
            "grouped_without_dragged",
            "grouped_start",
            "ungrouped_start",
            "if dragged.pinned",
            "if dragged.group_id.is_some()",
        )
        return self.missing_token_failures(
            path,
            required,
            "drop rules must keep grouped, pinned, and ungrouped regions distinct",
        )

    def state_action_test_failures(self, path: Path) -> list[str]:
        required = (
            "pinned_tabs_are_before_grouped_tabs_and_bulk_close_uses_that_visual_order",
            "visual_tabs_keep_pinned_before_declared_group_order",
            "close_to_right_after_pin_uses_pinned_before_group_visual_order",
            "pinning_grouped_tab_removes_group_membership_and_moves_to_fixed_region",
            "move_to_group_rejects_pinned_and_ungroupable_tabs",
            "closed_tab_history_restores_last_closed_tab_through_typed_action",
            "drop_rules_keep_grouped_prefix_and_pinned_region_distinct",
            "WorkspaceTabBarAction::CloseToLeft",
            "WorkspaceTabBarAction::RestoreClosedTab",
            "WorkspaceTabBarEvent::TabGroupChanged",
            "WorkspaceTabBarEvent::TabRestored",
            "WorkspaceTabDropRules::can_accept",
        )
        return self.missing_token_failures(
            path,
            required,
            "state/action tests must cover visual order and action order together",
        )

    def api_contract_test_failures(self, path: Path) -> list[str]:
        required = (
            "all_tab_context_command_ids_round_trip_to_public_actions",
            "WorkspaceTabContextCommand::from_id(command.id())",
            "WorkspaceTabContextCommand::CloseToLeft",
            "WorkspaceTabContextCommand::RestoreClosed",
            "WorkspaceTabContextCommand::Unpin",
            "WorkspaceTabContextCommand::MoveToNewGroup",
            "WorkspaceTabContextCommand::MoveToGroup",
        )
        return self.missing_token_failures(
            path,
            required,
            "workspace tab API tests must cover context command id round-trips",
        )

    def storybook_context_order_failures(self, path: Path) -> list[str]:
        if not path.exists():
            return []
        source = self.read(path)
        if "self.core_visual_tab_ids()" not in source:
            return [
                f"{self.relative(path)}: Storybook context close order must use core visual tab order"
            ]
        return []
