from pathlib import Path


class StorybookContextItemIdBridgeFailuresMethods:
    def storybook_context_item_id_bridge_failures(self, paths: tuple[Path, ...]) -> list[str]:
        types, menu, tabs_tests, tabs_group_tests, closeable_tests, closeable_no_group_tests = paths
        failures: list[str] = []
        failures.extend(
            self.missing_token_failures(
                types,
                (
                    "CloseableTabContextCommand::from_id",
                    "CloseableTabGroupContextCommand::from_id",
                    "from_item_id",
                    "move_to_group_id_from_item_id",
                    "MoveToExistingGroup",
                    "to_context_menu_items",
                    "group_submenu_item",
                    "Self::NewGroup.id()",
                ),
                "Storybook tabs context menu must parse rendered item ids through core commands",
            )
        )
        failures.extend(
            self.missing_token_failures(
                menu,
                (
                    "items.get(index)",
                    "TabsContextMenuCommand::from_item_id",
                    "visible_items(menu)",
                    "push_visible_item",
                ),
                "Storybook tabs context menu click must use rendered item id instead of parallel command index",
            )
        )
        failures.extend(
            self.missing_token_failures(
                tabs_tests,
                (
                    "tabs_context_menu_click_uses_rendered_item_id_not_parallel_index",
                    "items[0]",
                    "id = \"pin\"",
                    "tabs_context_menu_restores_last_closed_tab_through_core_action",
                    "RESTORE_CLOSED_INDEX",
                    "closeable_tab_restored",
                    "tabs_context_menu_moves_to_selected_existing_group_not_fixed_default",
                    "move-to-group:docs",
                    "\"Review\"",
                    "\"グループに追加\"",
                    "tabs_context_menu_without_existing_groups_uses_direct_new_group_action",
                    "!pinned_labels.contains(&\"新しいグループを作成\")",
                    "tabs_context_menu_hides_group_commands_for_ungroupable_tab",
                    "scratch.groupable = false",
                ),
                "Storybook tabs tests must reject menu item id and command index drift",
            )
        )
        failures.extend(
            self.missing_token_failures(
                tabs_group_tests,
                (
                    "tabs_group_header_context_menu_toggles_collapse_through_core_action",
                    "items[1]",
                    "id = \"rename\"",
                    "group_context_rename",
                ),
                "Storybook group context tests must reject menu item id and command index drift",
            )
        )
        failures.extend(
            self.missing_token_failures(
                closeable_tests,
                (
                    "closeable_tab_strip_context_menu_click_uses_rendered_item_id",
                    "items[0]",
                    "id = \"pin\"",
                    "closeable_tab_pin_changed",
                    "closeable_tab_strip_context_menu_restores_last_closed_tab",
                    "closeable_tab_restored",
                    "closeable_tab_strip_context_menu_moves_to_selected_existing_group",
                    "\"Review\"",
                    "\"グループに追加\"",
                    "!pinned_labels.contains(&\"新しいグループを作成\")",
                    "closeable_tab_strip_context_menu_hides_group_commands_for_ungroupable_tab",
                    "scratch.groupable = false",
                ),
                    "Storybook closeable-tab-strip tests must reject menu item id and command index drift",
            )
        )
        failures.extend(
            self.missing_token_failures(
                closeable_no_group_tests,
                (
                    "closeable_tab_strip_context_menu_without_existing_groups_uses_direct_new_group_action",
                    "\"新しいグループを作成\"",
                    "!labels.contains(&\"グループに追加\")",
                    "tab_context_new_group",
                    "closeable_tab_group_changed",
                    "context-group",
                ),
                "Storybook closeable-tab-strip tests must cover direct new group without existing groups",
            )
        )
        return failures

    def storybook_move_order_failures(self, path: Path) -> list[str]:
        if not path.exists():
            return []
        required = (
            "fn move_active_right",
            "let visual_ids = self.core_visual_tab_ids();",
            "to_visual_index: from + 1",
        )
        return self.missing_token_failures(
            path,
            required,
            "Storybook tab move must use the shared visual tab order",
        )
