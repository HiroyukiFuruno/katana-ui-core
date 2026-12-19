from __future__ import annotations



class SelectionListPresetInstanceContractFailuresMethods:
    def selection_list_preset_instance_contract_failures(self) -> list[str]:
        return self.specific_instance_interaction_contract_failures(
            "selection-list preset",
            "visual_interaction_selection_list_preset_tests.rs",
            (
                "selection_list_window_interaction_keeps_instance_state_isolated_across_presets",
                "state.select_instance(PRIMARY_INSTANCE)",
                "state.select_instance(SECONDARY_INSTANCE)",
                "state.select_preset(MULTI_PRESET)",
                "selection_list_multi_mask",
                "component_body_pixel_diff",
            ),
        )

    def menu_instance_interaction_contract_failures(self) -> list[str]:
        return self.specific_instance_interaction_contract_failures(
            "menu",
            "visual_interaction_menu_tests.rs",
            (
                "menu_window_interaction_keeps_open_select_shortcut_instance_isolated",
                "menu_shortcut_activation_keeps_instance_state_isolated",
                "state.select_instance(PRIMARY_INSTANCE)",
                "state.select_instance(SECONDARY_INSTANCE)",
                "menu_open",
                "menu_select",
                "menu_shortcut_activate",
                "component_body_pixel_diff",
            ),
        )

    def text_input_instance_interaction_contract_failures(self) -> list[str]:
        return self.specific_instance_interaction_contract_failures(
            "text-input",
            "visual_interaction_text_input_state_tests.rs",
            (
                "text_input_preset_tab_switching_keeps_runtime_state_isolated",
                "text_input_keyboard_routes_to_selected_instance_state",
                'state.select_instance("text-input.primary")',
                'state.select_instance("text-input.secondary")',
                "apply_text_input_key",
                "text_input_value_for",
                "assert_ne!",
            ),
        )

    def text_area_instance_interaction_contract_failures(self) -> list[str]:
        return self.specific_instance_interaction_contract_failures(
            "text-area",
            "visual_interaction_text_area_state_tests.rs",
            (
                "text_area_state_store_keeps_instance_value_focus_and_caret_isolated",
                "text_area_keyboard_routes_to_selected_instance_state",
                'state.select_instance("text-area.primary")',
                'state.select_instance("text-area.secondary")',
                "apply_text_area_key",
                "text_area_value_for",
                "assert_ne!",
            ),
        )

    def side_menu_instance_interaction_contract_failures(self) -> list[str]:
        return self.specific_instance_interaction_contract_failures(
            "side-menu",
            "visual_interaction_side_menu_tests.rs",
            (
                "side_menu_window_interaction_keeps_instance_state_isolated",
                "state.select_instance(PRIMARY_INSTANCE)",
                "state.select_instance(SECONDARY_INSTANCE)",
                "side_menu_select",
                "route=1 focus=1",
                "component_body_pixel_diff",
            ),
        )

    def tree_view_instance_interaction_contract_failures(self) -> list[str]:
        return self.specific_instance_interaction_contract_failures(
            "tree-view",
            "visual_interaction_tree_view_tests.rs",
            (
                "tree_view_window_interaction_keeps_instance_state_isolated",
                "tree_view_context_menu_keeps_instance_state_isolated",
                "tree_view_setting_action_keeps_instance_setting_isolated",
                "state.select_instance(PRIMARY_INSTANCE)",
                "state.select_instance(SECONDARY_INSTANCE)",
                "tree_click_toggle",
                "tree_context_menu",
                "tree.context_menu=enabled",
                "apply_context_click_for_test",
                "layout_metrics::inspector_setting_row_hit_rect",
                "component_body_pixel_diff",
            ),
        )

    def color_picker_instance_interaction_contract_failures(self) -> list[str]:
        return self.specific_instance_interaction_contract_failures(
            "color-picker-rgba",
            "visual_interaction_color_picker_options_tests.rs",
            (
                "color_picker_window_interaction_keeps_drag_value_callback_and_blocked_state_isolated",
                "color_picker_readonly_and_disabled_preview_clicks_do_not_mutate_color",
                "state.select_instance(PRIMARY_INSTANCE)",
                "state.select_instance(SECONDARY_INSTANCE)",
                "color_drag",
                "rgba_changed",
                "color_picker_readonly_blocked",
                "color_picker_disabled_blocked",
                "color_picker.rgba_label()",
                "assert_color_picker_runtime",
                "option_state()",
                "has_committed_color",
                "callback_action()",
                "blocks_writes",
                "blocks_focus",
                "component_body_pixel_diff",
            ),
        )
