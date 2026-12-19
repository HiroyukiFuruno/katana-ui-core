from __future__ import annotations



class ButtonFamilyInteractionContractFailuresMethods:
    def button_family_interaction_contract_failures(self) -> list[str]:
        hover_source = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/visual_interaction_button_hover_tests.rs"
        )
        button_source = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/visual_interaction_button_center_tests.rs"
        )
        menu_source = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/visual_interaction_menu_button_tests.rs"
        )
        cursor_source = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/window_interaction/tests/button_operation_tests.rs"
        )
        operation_source = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/window_interaction/button_operation.rs"
        )
        required_sources = (
            (
                "button hover contract",
                hover_source,
                (
                    "hover_draws_visible_border_for_all_button_surfaces",
                    "hover_border",
                    "must not use text color",
                ),
            ),
            (
                "button measured center contract",
                button_source,
                (
                    "button_label_center_uses_measured_text_width",
                    "measure_button_label_width",
                    "centered_label_x_for_test",
                ),
            ),
            (
                "menu-button hover contract",
                menu_source,
                (
                    "menu_button_hover_draws_shared_button_family_border_token",
                    "hover_border",
                    "ThemeSnapshot::dark",
                ),
            ),
            (
                "button cursor contract",
                cursor_source,
                (
                    "BUTTON_FAMILY_CURSOR_PAGES",
                    '"menu-button"',
                    "StorybookCursorStyle::PointingHand",
                ),
            ),
            (
                "button preview cursor route",
                operation_source,
                (
                    "uses_clickable_preview_cursor",
                    'page == "menu-button"',
                ),
            ),
            (
                "button option state contract",
                self.read_optional(
                    "crates/katana-ui-core-storybook/src/visual/visual_inspector_button_preset_tests.rs"
                ),
                (
                    "button_inspector_rows_apply_action_event_and_state_for_every_button_page",
                    "button_option_apply",
                    "button_option_changed",
                    "control.state_label(state.screen_state.button_options)",
                ),
            ),
        )
        failures: list[str] = []
        for label, source, tokens in required_sources:
            if not source:
                failures.append(f"{label} is missing")
                continue
            failures.extend(
                f"{label} missing token: {token}"
                for token in tokens
                if token not in source
            )
        return failures

    def button_family_instance_interaction_contract_failures(self) -> list[str]:
        return self.specific_instance_interaction_contract_failures(
            "button family",
            "visual_interaction_button_instance_tests.rs",
            (
                "button_family_window_interaction_keeps_instance_state_isolated_across_presets",
                "state.select_instance(PRIMARY_INSTANCE)",
                "state.select_instance(SECONDARY_INSTANCE)",
                "StorybookButtonOptionControl::Label",
                "button_option_apply",
                "button_pressed",
                "component_body_pixel_diff",
            ),
        )

    def selection_instance_interaction_contract_failures(self) -> list[str]:
        source = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/visual_interaction_selection_instance_tests.rs"
        )
        visual_mod = self.visual_module_graph()
        failures: list[str] = []
        if not source:
            failures.append("selection instance interaction tests are missing")
            return failures
        required = (
            "select_box_window_interaction_keeps_instance_state_isolated",
            "combo_box_window_interaction_keeps_instance_state_isolated",
            "search_box_window_interaction_keeps_instance_state_isolated",
            "selection_list_window_interaction_keeps_instance_state_isolated",
            "state.select_instance(PRIMARY_INSTANCE)",
            "state.select_instance(SECONDARY_INSTANCE)",
            "component_body_pixel_diff",
        )
        failures.extend(
            f"selection instance interaction test missing token: {token}"
            for token in required
            if token not in source
        )
        if "visual_interaction_selection_instance_tests" not in visual_mod:
            failures.append(
                "selection instance interaction tests are not wired into visual/mod.rs"
            )
        return failures
