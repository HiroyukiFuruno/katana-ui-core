from pathlib import Path


class TabsChecks:
    def storybook_closeable_tab_strip_core_bridge_failures(
        self, storybook_src: Path
    ) -> list[str]:
        dedicated = storybook_src / "visual/dedicated_closeable_tab_strip.rs"
        tests = (
            storybook_src / "visual/visual_interaction_closeable_tab_strip_tests.rs"
        )
        if not dedicated.exists() and not tests.exists():
            return []

        sources = (
            dedicated,
            storybook_src / "visual/screen_state_tabs_bridge.rs",
            storybook_src / "visual/window_interaction/button_operation.rs",
            storybook_src / "visual/window_interaction/button_operation/tabs_operation.rs",
            storybook_src / "visual/window_interaction/context_click.rs",
            tests,
            storybook_src / "visual/visual_interaction_closeable_tab_strip_context_tests.rs",
        )
        combined = "\n".join(self.read(path) for path in sources if path.exists())
        required_tokens = (
            "dedicated_closeable_tab_strip::tab_hit_at",
            "register_closeable_tab_strip_select",
            "CloseableTabStripAction::SelectTab",
            "CloseableTabStripSelect",
            "context_menu_command_at",
            "closeable_tab_strip_context_target",
            "closeable_tab_strip_component_click_selects_real_core_tab",
            "closeable_tab_strip_context_menu_uses_real_core_commands",
            "closeable_tab_strip_tab_context_menu_applies_workspace_tab_commands",
            "closeable_tab_strip_context_menu_keeps_pinned_tabs_fixed_until_unpinned",
            "CLOSE_OTHERS_INDEX",
            "CLOSE_RIGHT_INDEX",
            "MOVE_TO_GROUP_INDEX",
        )
        return [
            "crates/katana-ui-core-storybook/src/visual: "
            f"closeable-tab-strip live core bridge missing token `{token}`"
            for token in required_tokens
            if token not in combined
        ]

    def storybook_tabs_core_bridge_failures(self, storybook_src: Path) -> list[str]:
        tabs_state = storybook_src / "visual/screen_state_tabs.rs"
        tabs_context = storybook_src / "visual/screen_state_tabs_context.rs"
        if not tabs_state.exists() and not tabs_context.exists():
            return []
        tabs_core = storybook_src / "visual/screen_state_tabs_core.rs"
        if not tabs_core.exists():
            return [
                "crates/katana-ui-core-storybook/src/visual/screen_state_tabs_core.rs: Storybook tabs must route through core CloseableTabStrip actions"
            ]
        source = self.read(tabs_core)
        required_tokens = (
            "CloseableTabStripAction",
            "CloseableTabStripEvent",
            "apply_core_tab_action",
            "apply_core_tab_action_confirming_dirty",
            "CloseableTabStripEvent::name",
        )
        failures = [
            f"{self.relative(tabs_core)}: Storybook tabs core bridge missing token `{token}`"
            for token in required_tokens
            if token not in source
        ]
        if tabs_context.exists():
            context_source = self.read(tabs_context)
            tabs_group_context = storybook_src / "visual/screen_state_tabs_group_context.rs"
            if tabs_group_context.exists():
                context_source = f"{context_source}\n{self.read(tabs_group_context)}"
            tabs_context_types = (
                storybook_src / "visual/screen_state_tabs_context_menu_types.rs"
            )
            if tabs_context_types.exists():
                context_source = f"{context_source}\n{self.read(tabs_context_types)}"
            required_context_tokens = (
                "CloseableTabContextMenu::menu",
                "TabsContextMenuCommand::for_group",
                "ContextMenuAnchor::Pointer",
                "context_node.props().context_menu.items",
                "CloseableTabContextCommand::from_id",
                "CloseableTabGroupContextCommand::from_id",
                "from_item_id",
                "open_context_menu_for_group",
            )
            failures.extend(
                f"{self.relative(tabs_context)}: Storybook tabs context menu bridge missing token `{token}`"
                for token in required_context_tokens
                if token not in context_source
            )
        failures.extend(self.storybook_tabs_direct_pin_icon_failures(storybook_src))
        return failures

    def storybook_tabs_direct_pin_icon_failures(
        self, storybook_src: Path
    ) -> list[str]:
        dedicated_tabs = storybook_src / "visual/dedicated_tabs.rs"
        if not dedicated_tabs.exists():
            return []

        sources = (
            storybook_src / "visual/dedicated_tabs.rs",
            storybook_src / "visual/dedicated_tabs_layout.rs",
            storybook_src / "visual/screen_state_tabs.rs",
            storybook_src / "visual/screen_state_tabs_bridge.rs",
            storybook_src / "visual/window_interaction/button_operation.rs",
            storybook_src / "visual/window_interaction/button_operation/tabs_operation.rs",
            storybook_src / "visual/visual_interaction_tabs_tests.rs",
            storybook_src / "visual/visual_interaction_tabs_parity_tests.rs",
        )
        combined = "\n".join(self.read(path) for path in sources if path.exists())
        required_tokens = (
            "pin_icon_hit_at",
            "pin_icon_rect_for_test",
            "TabsPinIcon",
            "register_tabs_pin_icon_unpin",
            "unpin_tab_by_icon",
            "CloseableTabStripAction::UnpinTab",
            "tab_pin_icon_unpin",
            "direct-icon",
            "tabs_pinned_icon_click_directly_unpins_tab",
        )
        return [
            f"{self.relative(dedicated_tabs)}: Storybook tabs direct pin icon contract missing token `{token}`"
            for token in required_tokens
            if token not in combined
        ]
