from __future__ import annotations



class SettingsListInstanceInteractionContractFailuresMethods:
    def settings_list_instance_interaction_contract_failures(self) -> list[str]:
        return self.specific_instance_interaction_contract_failures(
            "settings-list",
            "visual_interaction_settings_list_options_tests.rs",
            (
                "settings_list_window_interaction_keeps_query_field_collapse_and_reset_instance_isolated",
                "state.select_instance(PRIMARY_INSTANCE)",
                "state.select_instance(SECONDARY_INSTANCE)",
                "settings_filter_update_collapse",
                "settings_field_changed",
                "settings_update_field",
                "settings_reset_field",
                "has_dirty_font_size",
                "has_query_filter",
                "has_collapsed_chat_section",
                "assert_settings_list_runtime",
                "option_state()",
                "options.label_workspace",
                "options.control_option_count",
                "options.reset_default",
                "component_body_pixel_diff",
            ),
        )

    def diagnostics_list_instance_interaction_contract_failures(self) -> list[str]:
        return self.specific_instance_interaction_contract_failures(
            "diagnostics-list",
            "visual_interaction_diagnostics_list_options_tests.rs",
            (
                "diagnostics_list_window_interaction_keeps_filter_bulk_fix_preview_instance_isolated",
                "state.select_instance(PRIMARY_INSTANCE)",
                "state.select_instance(SECONDARY_INSTANCE)",
                "diagnostic_fix_preview",
                "diagnostic_fix_preview_toggled",
                "diagnostic_bulk_apply",
                "has_error_filter",
                "has_bulk_applied",
                "has_fix_preview",
                "assert_diagnostics_list_runtime",
                "option_state()",
                "settings_diagnostics_option",
                "molecule_settings_changed",
                "state.screen_state.last_setting_value",
                "options.group_by_source",
                "options.sort_by_location",
                "options.virtualization_windowed",
                "options.fix_preview_collapsed",
                "component_body_pixel_diff",
            ),
        )

    def breadcrumb_instance_interaction_contract_failures(self) -> list[str]:
        return self.specific_instance_interaction_contract_failures(
            "breadcrumb",
            "visual_interaction_breadcrumb_state_tests.rs",
            (
                "breadcrumb_window_interaction_keeps_instance_state_isolated",
                "state.select_instance(PRIMARY_INSTANCE)",
                "state.select_instance(SECONDARY_INSTANCE)",
                "breadcrumb_selected_index",
                "route=2",
                "component_body_pixel_diff",
            ),
        )

    def status_bar_instance_interaction_contract_failures(self) -> list[str]:
        return self.specific_instance_interaction_contract_failures(
            "status-bar",
            "visual_interaction_status_bar_state_tests.rs",
            (
                "status_bar_window_interaction_keeps_instance_state_isolated",
                "state.select_instance(PRIMARY_INSTANCE)",
                "state.select_instance(SECONDARY_INSTANCE)",
                "status_bar_segment_popover",
                "open_popover=progress",
                "component_body_pixel_diff",
            ),
        )

    def toolbar_instance_interaction_contract_failures(self) -> list[str]:
        return self.specific_instance_interaction_contract_failures(
            "toolbar",
            "visual_interaction_toolbar_state_tests.rs",
            (
                "toolbar_window_interaction_keeps_instance_state_isolated",
                "toolbar_window_interaction_disabled_action_does_not_mutate_state",
                "toolbar_window_interaction_disabled_split_does_not_mutate_state",
                "state.select_instance(PRIMARY_INSTANCE)",
                "state.select_instance(SECONDARY_INSTANCE)",
                "tool_toggle",
                "hovered_toolbar_action_index",
                "ACTION_DISABLED_PRESET_INDEX",
                "SPLIT_DISABLED_PRESET_INDEX",
                "component_body_pixel_diff",
            ),
        )

    def tabs_instance_interaction_contract_failures(self) -> list[str]:
        return self.specific_instance_interaction_contract_failures(
            "tabs",
            "visual_interaction_tabs_state_tests.rs",
            (
                "tabs_window_interaction_keeps_instance_state_isolated",
                "state.select_instance(PRIMARY_INSTANCE)",
                "state.select_instance(SECONDARY_INSTANCE)",
                "TabsScreenAction::AddTab",
                "TabsScreenAction::TogglePinActive",
                "component_body_pixel_diff",
            ),
        )

    def closeable_tab_strip_instance_interaction_contract_failures(self) -> list[str]:
        return self.specific_instance_interaction_contract_failures(
            "closeable-tab-strip",
            "visual_interaction_closeable_tab_strip_state_tests.rs",
            (
                "closeable_tab_strip_window_interaction_keeps_instance_state_isolated",
                "state.select_instance(PRIMARY_INSTANCE)",
                "state.select_instance(SECONDARY_INSTANCE)",
                "TabsScreenAction::AddTab",
                "TabsScreenAction::CloseActive",
                "component_body_pixel_diff",
            ),
        )
