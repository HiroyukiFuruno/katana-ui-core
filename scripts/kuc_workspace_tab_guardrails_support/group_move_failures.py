from pathlib import Path


class GroupMoveFailuresMethods:
    def group_move_failures(self, paths: tuple[Path, ...]) -> list[str]:
        (
            actions,
            bar,
            apply_action,
            commands,
            events,
            groups,
            tests,
            storybook,
            storybook_move_tests,
            storybook_group_tests,
            closeable_group_tests,
        ) = paths
        failures: list[str] = []
        failures.extend(
            self.missing_token_failures(
                actions,
                (
                    "MoveGroup",
                    "SetGroupColor",
                    "Ungroup",
                    "CloseGroup",
                    "group_id: WorkspaceTabGroupId",
                    "to_index: usize",
                ),
                "workspace tab groups must expose typed group actions",
            )
        )
        failures.extend(
            self.missing_token_failures(
                apply_action if apply_action.exists() else bar,
                (
                    "WorkspaceTabBarAction::MoveGroup",
                    "self.move_group(group_id, to_index)",
                    "WorkspaceTabBarAction::SetGroupColor",
                    "self.set_group_color(group_id, color)",
                    "WorkspaceTabBarAction::Ungroup",
                    "self.ungroup(group_id)",
                    "WorkspaceTabBarAction::CloseGroup",
                    "self.close_group(group_id)",
                ),
                "workspace tab bar must apply typed group actions",
            )
        )
        failures.extend(
            self.missing_token_failures(
                commands,
                (
                    "pub fn move_group_action",
                    "pub fn set_group_color_action",
                    "WorkspaceTabBarAction::MoveGroup",
                    "WorkspaceTabBarAction::SetGroupColor",
                    "WorkspaceTabBarAction::Ungroup",
                    "WorkspaceTabBarAction::CloseGroup",
                ),
                "group context commands must map group commands to public typed actions",
            )
        )
        failures.extend(
            self.missing_token_failures(
                events,
                (
                    "GroupReordered",
                    "GroupColorChanged",
                    "GroupRemoved",
                    "closeable_tab_group_reordered",
                    "closeable_tab_group_color_changed",
                    "closeable_tab_group_removed",
                ),
                "workspace tab groups must emit typed group events",
            )
        )
        failures.extend(
            self.missing_token_failures(
                groups,
                (
                    "fn move_group",
                    "fn set_group_color",
                    "fn ungroup",
                    "fn close_group",
                    "WorkspaceTabBarEvent::GroupReordered",
                    "WorkspaceTabBarEvent::GroupColorChanged",
                    "WorkspaceTabBarEvent::GroupRemoved",
                ),
                "workspace tab group actions must mutate declared group state",
            )
        )
        failures.extend(
            self.missing_token_failures(
                tests,
                (
                    "move_group_reorders_declared_groups_and_visual_tabs",
                    "move_group_clamps_out_of_range_target_index_to_last_declared_group",
                    "group_color_ungroup_and_close_group_emit_typed_events",
                    "WorkspaceTabBarAction::MoveGroup",
                    "WorkspaceTabBarAction::SetGroupColor",
                    "WorkspaceTabBarAction::Ungroup",
                    "WorkspaceTabBarAction::CloseGroup",
                    "WorkspaceTabBarEvent::GroupReordered",
                    "WorkspaceTabBarEvent::GroupColorChanged",
                    "WorkspaceTabBarEvent::GroupRemoved",
                ),
                "state/action tests must cover group actions and visual order",
            )
        )
        failures.extend(
            self.missing_token_failures(
                storybook,
                (
                    "move_group_from_context",
                    "set_group_color_from_context",
                    "ungroup_from_context",
                    "close_group_from_context",
                    "CloseableTabGroupContextCommand::move_group_action",
                    "CloseableTabGroupContextCommand::set_group_color_action",
                    "CloseableTabGroupContextCommand::Ungroup",
                    "CloseableTabGroupContextCommand::Close",
                ),
                "Storybook group context commands must bridge to core typed actions",
            )
        )
        failures.extend(
            self.missing_token_failures(
                storybook_move_tests,
                (
                    "tabs_group_header_context_menu_move_reorders_groups_through_core_action",
                    "tabs_group_header_context_menu_move_wraps_last_group_to_first_through_core_action",
                    "target_index=0",
                    "target_index=1",
                    "closeable_tab_group_reordered",
                ),
                "Storybook tests must prove group context move reorders real tabs",
            )
        )
        failures.extend(
            self.missing_token_failures(
                storybook_group_tests,
                (
                    "tabs_group_header_context_menu_applies_color_ungroup_and_close",
                    "closeable_tab_group_color_changed",
                    "closeable_tab_group_removed",
                ),
                "Storybook tests must prove group context commands mutate real tabs",
            )
        )
        failures.extend(
            self.missing_token_failures(
                closeable_group_tests,
                (
                    "closeable_tab_strip_group_header_context_menu_moves_ungroups_and_uses_rendered_item_ids",
                    "items[1]",
                    "id = \"rename\"",
                    "GROUP_MOVE_INDEX",
                    "GROUP_UNGROUP_INDEX",
                    "closeable_tab_group_reordered",
                    "closeable_tab_group_removed",
                ),
                "Closeable-tab-strip tests must prove group header commands mutate real tabs",
            )
        )
        return failures
