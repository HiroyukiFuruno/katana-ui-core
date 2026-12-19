from __future__ import annotations



class CloseableTabStripContextMenuContractFailuresMethods:
    def closeable_tab_strip_context_menu_contract_failures(self) -> list[str]:
        test_source = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/visual_interaction_closeable_tab_strip_context_tests.rs"
        )
        support_source = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/visual_interaction_closeable_tab_strip_context_support.rs"
        )
        source = "\n".join((test_source, support_source))
        visual_mod = self.visual_module_graph()
        tokens = (
            "closeable_tab_strip_tab_context_menu_applies_workspace_tab_commands",
            "closeable_tab_strip_context_menu_keeps_pinned_tabs_fixed_until_unpinned",
            "CLOSE_OTHERS_INDEX",
            "CLOSE_ALL_INDEX",
            "CLOSE_RIGHT_INDEX",
            "CLOSE_LEFT_INDEX",
            "NEW_GROUP_INDEX",
            "MOVE_TO_GROUP_INDEX",
            "apply_context_click_for_test",
            "click_tab_context_command",
        )
        failures: list[str] = []
        if not source:
            return ["closeable-tab-strip context menu interaction tests are missing"]
        failures.extend(
            f"closeable-tab-strip context menu test missing token: {token}"
            for token in tokens
            if token not in source
        )
        if "visual_interaction_closeable_tab_strip_context_tests" not in visual_mod:
            failures.append(
                "closeable-tab-strip context menu tests are not wired into visual/mod.rs"
            )
        if "visual_interaction_closeable_tab_strip_context_support" not in visual_mod:
            failures.append(
                "closeable-tab-strip context menu support is not wired into visual/mod.rs"
            )
        return failures

    def context_menu_interaction_contract_failures(self) -> list[str]:
        source = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/visual_interaction_context_menu_tests.rs"
        )
        interaction = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/window_interaction/context_click.rs"
        )
        screen_state = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/screen_state_context_menu.rs"
        )
        tokens = (
            "context_menu_preview_submenu_and_item_selection_use_real_core_actions",
            "apply_context_click_for_test",
            "dedicated_context_menu_popup::insert_row_rect",
            "dedicated_context_menu_popup::submenu_link_rect",
            "context_menu_submenu_opened",
            "context_menu_item_selected",
            "ContextMenuAction::OpenSubmenu",
            "ContextMenuAction::Activate",
            "context_menu_command_at",
        )
        combined = "\n".join((source, interaction, screen_state))
        if not source:
            return ["context-menu live submenu selection tests are missing"]
        return [
            f"context-menu interaction contract missing token: {token}"
            for token in tokens
            if token not in combined
        ]

    def context_menu_instance_interaction_contract_failures(self) -> list[str]:
        return self.specific_instance_interaction_contract_failures(
            "context-menu",
            "visual_interaction_context_menu_tests.rs",
            (
                "context_menu_window_interaction_keeps_context_action_instance_isolated",
                "state.select_instance(PRIMARY_INSTANCE)",
                "state.select_instance(SECONDARY_INSTANCE)",
                "apply_context_click_for_test",
                "dedicated_context_menu_popup::insert_row_rect",
                "dedicated_context_menu_popup::submenu_link_rect",
                "context_menu_select_item",
                "component_body_pixel_diff",
            ),
        )

    def specific_instance_interaction_contract_failures(
        self, label: str, file_name: str, tokens: tuple[str, ...]
    ) -> list[str]:
        source = self.wired_module_source(
            f"crates/katana-ui-core-storybook/src/visual/{file_name}"
        )
        visual_mod = self.visual_module_graph()
        module = file_name.removesuffix(".rs")
        failures: list[str] = []
        if not source:
            failures.append(f"{label} instance interaction tests are missing")
            return failures
        failures.extend(
            f"{label} instance interaction test missing token: {token}"
            for token in tokens
            if token not in source
        )
        if module not in visual_mod:
            failures.append(f"{label} instance interaction tests are not wired into visual/mod.rs")
        return failures

    def binary_choice_instance_interaction_contract_failures(self) -> list[str]:
        source = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/visual_interaction_binary_choice_state_tests.rs"
        )
        visual_mod = self.visual_module_graph()
        failures: list[str] = []
        if not source:
            failures.append("binary choice instance interaction tests are missing")
            return failures
        required = (
            "checkbox_window_interaction_keeps_instance_state_isolated",
            "radio_window_interaction_keeps_instance_state_isolated",
            "checkbox_window_interaction_disabled_toggle_does_not_mutate_state",
            "state.select_instance(CHECKBOX_PRIMARY_INSTANCE)",
            "state.select_instance(CHECKBOX_SECONDARY_INSTANCE)",
            "state.select_instance(RADIO_PRIMARY_INSTANCE)",
            "state.select_instance(RADIO_SECONDARY_INSTANCE)",
            "checkbox_toggle",
            "radio_select",
            "DISABLED_PRESET_INDEX",
            "component_body_pixel_diff",
        )
        failures.extend(
            f"binary choice instance interaction test missing token: {token}"
            for token in required
            if token not in source
        )
        if "visual_interaction_binary_choice_state_tests" not in visual_mod:
            failures.append(
                "binary choice instance interaction tests are not wired into visual/mod.rs"
            )
        return failures
