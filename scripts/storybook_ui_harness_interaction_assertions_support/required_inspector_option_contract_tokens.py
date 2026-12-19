from __future__ import annotations
from guardrails.rust_source import read_module


class RequiredInspectorOptionContractTokensMethods:
    @staticmethod
    def required_inspector_option_contract_tokens() -> tuple[str, ...]:
        return (
            "inspector_settings_rows_include_every_option_contract_for_each_story",
            "inspector_setting_rows_apply_each_clicked_option_contract",
            "inspector_setting_rows_repaint_representative_preview_contracts",
            "button_option_controls_match_storybook_option_contract",
            "button_inspector_controls_apply_each_button_option_contract",
            "button_inspector_rows_select_matching_preset_tabs",
            "button_options::preset_index_for_control",
            "inspector_rows_select_preset_tabs_for_every_non_button_option",
            "expected_preset_index(page, option.setting, option_index)",
            "inspector_rows_select_matching_preset_tabs_for_option_focused_pages",
            "required_page_inspector_options_do_not_use_generic_fallback_status",
            "assert_not_generic_inspector_fallback",
            "state.preset_index",
            "text_area.vertical_scrollbar_visible",
            "text_area.horizontal_scrollbar_visible",
            "text_area.leading_slot.icon",
            "text_area.trailing_icon_buttons",
            "text_area.clear_action",
            "tabs.active_scroll",
            "StoryCatalog.examples()",
            "storybook_ui_option_contract::options_for_page",
            "inspector_rows::settings_rows",
            "apply_click(&mut state",
            "option.after",
            "option.setting, state.screen_state.state_label",
            "setting_is_visible",
            "ROW_MAX_CHARS",
            "StorybookButtonOptionControl::all()",
            "button_options::control_rect",
            "control.setting_name()",
        )

    def read_optional(self, relative: str) -> str:
        path = self.root / relative
        if not path.exists():
            return ""
        return read_module(path)

    def wired_module_source(self, relative: str) -> str:
        return "\n".join(self.sources.reachable_sources(relative))
