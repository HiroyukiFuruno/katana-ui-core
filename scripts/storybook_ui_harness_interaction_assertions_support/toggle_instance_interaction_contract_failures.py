from __future__ import annotations



class ToggleInstanceInteractionContractFailuresMethods:
    def toggle_instance_interaction_contract_failures(self) -> list[str]:
        source = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/visual_interaction_toggle_state_tests.rs"
        )
        visual_mod = self.visual_module_graph()
        failures: list[str] = []
        if not source:
            failures.append("toggle instance interaction tests are missing")
            return failures
        required = (
            "toggle_window_interaction_keeps_instance_state_isolated",
            "toggle_window_interaction_disabled_click_does_not_mutate_state",
            "state.select_instance(PRIMARY_INSTANCE)",
            "state.select_instance(SECONDARY_INSTANCE)",
            "toggle_change",
            "checked=true",
            "DISABLED_PRESET_INDEX",
            "component_body_pixel_diff",
        )
        failures.extend(
            f"toggle instance interaction test missing token: {token}"
            for token in required
            if token not in source
        )
        if "visual_interaction_toggle_state_tests" not in visual_mod:
            failures.append(
                "toggle instance interaction tests are not wired into visual/mod.rs"
            )
        return failures

    def segmented_toggle_instance_interaction_contract_failures(self) -> list[str]:
        source = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/visual_interaction_segmented_toggle_state_tests.rs"
        )
        visual_mod = self.visual_module_graph()
        failures: list[str] = []
        if not source:
            failures.append("segmented-toggle instance interaction tests are missing")
            return failures
        required = (
            "segmented_toggle_window_interaction_keeps_instance_state_isolated",
            "segmented_toggle_window_interaction_disabled_click_does_not_mutate_state",
            "state.select_instance(PRIMARY_INSTANCE)",
            "state.select_instance(SECONDARY_INSTANCE)",
            "segment_select",
            "segment=1",
            "DISABLED_PRESET_INDEX",
            "component_body_pixel_diff",
        )
        failures.extend(
            f"segmented-toggle instance interaction test missing token: {token}"
            for token in required
            if token not in source
        )
        if "visual_interaction_segmented_toggle_state_tests" not in visual_mod:
            failures.append(
                "segmented-toggle instance interaction tests are not wired into visual/mod.rs"
            )
        return failures

    def dynamic_array_instance_interaction_contract_failures(self) -> list[str]:
        source = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/visual_interaction_dynamic_array_editor_state_tests.rs"
        )
        visual_mod = self.visual_module_graph()
        failures: list[str] = []
        if not source:
            failures.append("dynamic-array-editor instance interaction tests are missing")
            return failures
        required = (
            "dynamic_array_editor_window_interaction_keeps_instance_state_isolated",
            "state.select_instance(PRIMARY_INSTANCE)",
            "state.select_instance(SECONDARY_INSTANCE)",
            "array_add",
            "array_reorder",
            "component_body_pixel_diff",
        )
        failures.extend(
            f"dynamic-array-editor instance interaction test missing token: {token}"
            for token in required
            if token not in source
        )
        if "visual_interaction_dynamic_array_editor_state_tests" not in visual_mod:
            failures.append(
                "dynamic-array-editor instance interaction tests are not wired into visual/mod.rs"
            )
        return failures

    def drag_and_drop_instance_interaction_contract_failures(self) -> list[str]:
        source = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/visual_interaction_drag_and_drop_state_tests.rs"
        )
        visual_mod = self.visual_module_graph()
        failures: list[str] = []
        if not source:
            failures.append("drag-and-drop instance interaction tests are missing")
            return failures
        required = (
            "drag_and_drop_window_interaction_keeps_instance_state_isolated",
            "state.select_instance(PRIMARY_INSTANCE)",
            "state.select_instance(SECONDARY_INSTANCE)",
            "dragging=true",
            "committed=true",
            "component_body_pixel_diff",
        )
        failures.extend(
            f"drag-and-drop instance interaction test missing token: {token}"
            for token in required
            if token not in source
        )
        if "visual_interaction_drag_and_drop_state_tests" not in visual_mod:
            failures.append(
                "drag-and-drop instance interaction tests are not wired into visual/mod.rs"
            )
        return failures

    def command_palette_instance_interaction_contract_failures(self) -> list[str]:
        return self.specific_instance_interaction_contract_failures(
            "command-palette",
            "visual_interaction_command_palette_options_tests.rs",
            (
                "command_palette_window_interaction_keeps_query_and_highlight_instance_isolated",
                "state.select_instance(PRIMARY_INSTANCE)",
                "state.select_instance(SECONDARY_INSTANCE)",
                "command_palette.query=theme",
                "command_palette.highlight=2",
                "assert_command_palette_runtime",
                "option_state()",
                "settings_command_palette_option",
                "molecule_settings_changed",
                "state.screen_state.last_setting_value",
                "command_palette.query()",
                "command_palette.highlighted_index()",
                "options.row_count",
                "options.provider_group_workspace_editor_app",
                "options.shortcut_display_visible",
                "component_body_pixel_diff",
            ),
        )
