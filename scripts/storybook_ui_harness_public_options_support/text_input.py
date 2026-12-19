from __future__ import annotations
from storybook_ui_harness_public_option_model import PublicOptionRequirement


class TextInputMethods:
    @classmethod
    def text_input(cls) -> tuple[PublicOptionRequirement, ...]:
        return (
            PublicOptionRequirement(
                "text-input", cls.ATOM_SOURCE, "pub fn value", "interaction.value"
            ),
            PublicOptionRequirement("text-input", cls.ATOM_SOURCE, "pub fn disabled", "disabled"),
            PublicOptionRequirement(
                "text-input", cls.ATOM_SOURCE, "pub fn font_role", "font_role"
            ),
            PublicOptionRequirement("text-input", cls.ATOM_SOURCE, "pub fn readonly", "readonly"),
            PublicOptionRequirement("text-input", cls.ATOM_SOURCE, "pub fn invalid", "validation"),
            PublicOptionRequirement(
                "text-input", cls.ATOM_SOURCE, "pub fn placeholder", "placeholder"
            ),
            PublicOptionRequirement(
                "text-input",
                cls.INPUT_SOURCE,
                "pub fn leading_slot",
                "text_entry.leading_slot_reserved",
            ),
            PublicOptionRequirement(
                "text-input",
                cls.INPUT_SOURCE,
                "pub fn leading_icon_slot",
                "text_entry.leading_slot.icon",
            ),
            PublicOptionRequirement(
                "text-input",
                cls.INPUT_SOURCE,
                "pub fn trailing_slot",
                "text_entry.trailing_slot_reserved",
            ),
            PublicOptionRequirement(
                "text-input",
                cls.INPUT_SOURCE,
                "pub fn trailing_icon_button",
                "text_entry.trailing_icon_buttons",
            ),
            PublicOptionRequirement(
                "text-input",
                cls.INPUT_SOURCE,
                "pub fn clear_action",
                "text_entry.clear_action",
            ),
            PublicOptionRequirement(
                "text-input",
                cls.INPUT_SOURCE,
                "pub fn input_background_token",
                "theme.input_bg",
            ),
            PublicOptionRequirement(
                "text-input",
                cls.INPUT_SOURCE,
                "pub fn submit_on_enter",
                "text_entry.submit_on_enter",
            ),
            PublicOptionRequirement("text-input", cls.INPUT_SOURCE, "pub fn ime_enabled", "ime"),
            PublicOptionRequirement(
                "text-input",
                cls.INPUT_SOURCE,
                "pub fn emoji_enabled",
                "text_entry.emoji_enabled",
            ),
        )

    @classmethod
    def text_area(cls) -> tuple[PublicOptionRequirement, ...]:
        mappings = (
            ("pub value:", "text_area.value"),
            ("pub placeholder:", "text_area.placeholder"),
            ("pub font_role:", "text_area.font_role"),
            ("pub disabled:", "text_area.disabled"),
            ("pub readonly:", "text_area.readonly"),
            ("pub invalid:", "text_area.invalid"),
            ("pub min_rows:", "text_area.min_rows"),
            ("pub max_rows:", "text_area.max_rows"),
            ("pub auto_grow:", "text_area.auto_grow"),
            ("pub wrap_policy:", "text_area.wrap_policy"),
            ("pub submit_key:", "text_area.submit_key"),
            ("pub newline_key:", "text_area.newline_key"),
            ("pub tab_behavior:", "text_area.tab_behavior"),
            ("pub ime_enabled:", "text_area.ime_enabled"),
            ("pub resize_enabled:", "text_area.resize_enabled"),
            ("pub vertical_scroll_enabled:", "text_area.vertical_scroll_enabled"),
            ("pub horizontal_scroll_enabled:", "text_area.horizontal_scroll_enabled"),
            ("pub vertical_scrollbar_visible:", "text_area.vertical_scrollbar_visible"),
            ("pub horizontal_scrollbar_visible:", "text_area.horizontal_scrollbar_visible"),
            ("pub leading_slot:", "text_area.leading_slot_reserved"),
            ("pub trailing_slot:", "text_area.trailing_slot_reserved"),
            ("pub trailing_icon_buttons:", "text_area.trailing_icon_buttons"),
            ("pub clear_action:", "text_area.clear_action"),
        )
        requirements = tuple(
            PublicOptionRequirement("text-area", cls.TEXT_AREA_SOURCE, token, setting)
            for token, setting in mappings
        )
        return (
            *requirements,
            PublicOptionRequirement(
                "text-area",
                cls.TEXT_AREA_BUILDER_SOURCE,
                "pub fn leading_icon_slot",
                "text_area.leading_slot.icon",
            ),
        )

    @classmethod
    def workspace_tabs(cls) -> tuple[PublicOptionRequirement, ...]:
        mappings = (
            (cls.TABS_ACTION_SOURCE, "AddTab", "tabs.add"),
            (cls.TABS_ACTION_SOURCE, "CloseTab", "tabs.close"),
            (cls.TABS_ACTION_SOURCE, "MoveTab", "tabs.move"),
            (cls.TABS_ACTION_SOURCE, "OpenOverflow", "tabs.overflow"),
            (cls.TABS_SCROLL_SOURCE, "pub fn follow_active", "tabs.active_scroll"),
            (cls.TABS_SOURCE, "pub icon:", "tabs.icon"),
            (cls.TABS_SOURCE, "pub dirty:", "tabs.dirty"),
            (cls.TABS_SOURCE, "pub pinned:", "tabs.pin"),
            (cls.TABS_SOURCE, "pub closeable:", "tabs.closeable"),
            (cls.TABS_SOURCE, "pub tone:", "tabs.tone"),
            (cls.TABS_SOURCE, "pub tooltip:", "tabs.tooltip"),
            (cls.TABS_SOURCE, "pub group_id:", "tabs.group"),
            (cls.TABS_SOURCE, "pub accessibility_label:", "tabs.accessibility_label"),
            (cls.TABS_SOURCE, "pub color:", "tabs.group_color"),
            (cls.TABS_SOURCE, "pub collapsed:", "tabs.group_collapsed"),
            (cls.TABS_SOURCE, "pub overflow_trigger_width:", "tabs.overflow_width"),
            (
                cls.TABS_SOURCE,
                "pub collapsed_group_auto_expand_ms:",
                "tabs.group_auto_expand",
            ),
        )
        return tuple(
            PublicOptionRequirement("tabs", source, token, setting)
            for source, token, setting in mappings
        )
