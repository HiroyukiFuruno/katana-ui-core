from __future__ import annotations
from guardrails.rust_source import read_module


class FailuresMethods:
    def failures(self) -> list[str]:
        source = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/window_interaction/tests/required_page_tests.rs"
        )
        if not source:
            return ["required Storybook pages must have window_interaction tests"]
        failures: list[str] = []
        for token in self.required_tokens():
            if token not in source:
                failures.append(
                    f"window_interaction required-page tests missing token: {token}"
                )
        for token in self.required_test_names():
            if token not in source:
                failures.append(
                    f"window_interaction required-page tests missing case: {token}"
                )
        failures.extend(self.layout_page_interaction_contract_failures())
        failures.extend(self.navigation_page_interaction_contract_failures())
        failures.extend(self.inspector_option_contract_failures())
        failures.extend(self.preset_distinct_contract_failures())
        failures.extend(self.preset_tab_scroll_clip_hit_contract_failures())
        failures.extend(self.screen_state_store_contract_failures())
        failures.extend(self.button_family_interaction_contract_failures())
        failures.extend(self.button_family_instance_interaction_contract_failures())
        failures.extend(self.text_input_instance_interaction_contract_failures())
        failures.extend(self.text_area_instance_interaction_contract_failures())
        failures.extend(self.binary_choice_instance_interaction_contract_failures())
        failures.extend(self.toggle_instance_interaction_contract_failures())
        failures.extend(self.segmented_toggle_instance_interaction_contract_failures())
        failures.extend(self.selection_instance_interaction_contract_failures())
        failures.extend(self.selection_list_preset_instance_contract_failures())
        failures.extend(self.menu_instance_interaction_contract_failures())
        failures.extend(self.side_menu_instance_interaction_contract_failures())
        failures.extend(self.tree_view_instance_interaction_contract_failures())
        failures.extend(self.color_picker_instance_interaction_contract_failures())
        failures.extend(self.settings_list_instance_interaction_contract_failures())
        failures.extend(self.diagnostics_list_instance_interaction_contract_failures())
        failures.extend(self.breadcrumb_instance_interaction_contract_failures())
        failures.extend(self.status_bar_instance_interaction_contract_failures())
        failures.extend(self.toolbar_instance_interaction_contract_failures())
        failures.extend(self.tabs_instance_interaction_contract_failures())
        failures.extend(self.closeable_tab_strip_instance_interaction_contract_failures())
        failures.extend(self.context_menu_interaction_contract_failures())
        failures.extend(self.context_menu_instance_interaction_contract_failures())
        failures.extend(self.closeable_tab_strip_context_menu_contract_failures())
        failures.extend(self.dynamic_array_instance_interaction_contract_failures())
        failures.extend(self.drag_and_drop_instance_interaction_contract_failures())
        failures.extend(self.panel_instance_interaction_contract_failures())
        failures.extend(self.command_palette_instance_interaction_contract_failures())
        failures.extend(self.option_semantic_state_contract_failures())
        return failures

    @staticmethod
    def required_tokens() -> tuple[str, ...]:
        return (
            "StoryRequirements::required_pages()",
            "StorybookInteractionSpec::for_page(page)",
            "preview_detail::component_action_hit_rect(page)",
            "click_rect",
            "component_body_pixel_diff",
            "other_preset_for(page, original_preset_index, stored_preset_index)",
        )

    @staticmethod
    def required_test_names() -> tuple[str, ...]:
        return (
            "every_required_page_has_screen_action_and_settings_paths",
            "every_required_page_click_repaints_component_body",
            "every_required_page_setting_repaints_component_body",
            "every_required_page_preset_tab_repaints_component_body",
            "every_required_page_keeps_action_state_separate_from_other_pages",
            "every_required_page_keeps_window_interaction_instances_separate",
            "every_required_page_keeps_settings_state_separate_from_other_pages",
            "every_required_page_keeps_action_and_settings_state_separate_between_presets",
        )

    def layout_page_interaction_contract_failures(self) -> list[str]:
        sources = self.visual_test_sources()
        required_pages = set(self.required_pages())
        contracts = {
            "align-center": (
                "align_center_window_interaction_click_updates_preview_state",
                "StorybookWindowState",
                "apply_click",
                '"align-center"',
                "align_measure",
                "alignment_changed",
            ),
            "scroll-area": (
                "scroll_area_window_interaction_scroll_updates_preview_state",
                "scroll_area_window_interaction_keeps_instance_scroll_state_isolated",
                "StorybookWindowState",
                "apply_scroll_delta_at_for_test",
                '"scroll-area"',
                "panel_scroll.preview_y",
                "state.select_instance(PRIMARY_INSTANCE)",
                "state.select_instance(SECONDARY_INSTANCE)",
                "component_body_pixel_diff",
            ),
        }
        failures: list[str] = []
        for page, tokens in contracts.items():
            if page not in required_pages:
                continue
            for token in tokens:
                if token not in sources:
                    failures.append(
                        f"{page}: missing specific window_interaction test token: {token}"
                    )
        return failures

    def navigation_page_interaction_contract_failures(self) -> list[str]:
        source = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/window_interaction/tests/preview_action_tests.rs"
        )
        if not source:
            return ["window_interaction preview action tests are missing"]
        tokens = (
            "side_menu_window_interaction_selects_route_and_repaints",
            '"side-menu"',
            "side_menu_select",
            "select_box_selected",
            "route=1 focus=1",
            "pixel_diff(&before, &after)",
        )
        return [
            f"side-menu window interaction contract missing token: {token}"
            for token in tokens
            if token not in source
        ]

    def visual_test_sources(self) -> str:
        visual_root = self.root / "crates/katana-ui-core-storybook/src/visual"
        sources: list[str] = []
        for pattern in ("visual_*_tests.rs", "window_interaction/tests/*.rs"):
            for path in sorted(visual_root.glob(pattern)):
                sources.append(read_module(path))
        return "\n".join(sources)
