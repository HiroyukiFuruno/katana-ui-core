from __future__ import annotations
from storybook_ui_harness_public_option_model import PublicOptionRequirement
from storybook_ui_harness_public_options_composite import CompositePublicOptionRequirements
from storybook_ui_harness_public_options_disclosure import DisclosurePublicOptionRequirements
from storybook_ui_harness_public_options_forms import FormPublicOptionRequirements
from storybook_ui_harness_public_options_runtime import RuntimePublicOptionRequirements
from storybook_ui_harness_public_options_structured import StructuredPublicOptionRequirements


class AllMethods:
    @classmethod
    def all(cls) -> tuple[PublicOptionRequirement, ...]:
        return (
            *cls.accordion(),
            *cls.context_menu(),
            *cls.diagnostics_list(),
            *cls.drag_and_drop(),
            *cls.empty_state(),
            *cls.settings_list(),
            *cls.shortcut_cheatsheet(),
            *cls.skeleton_cluster(),
            *cls.status_bar(),
            *cls.toolbar(),
            *cls.window_control_button_group(),
            *CompositePublicOptionRequirements.all(),
            *DisclosurePublicOptionRequirements.all(),
            *FormPublicOptionRequirements.all(),
            *RuntimePublicOptionRequirements.all(),
            *StructuredPublicOptionRequirements.all(),
        )

    @classmethod
    def accordion(cls) -> tuple[PublicOptionRequirement, ...]:
        mappings = (
            (cls.DISCLOSURE_MODEL_SOURCE, "pub fn open", "accordion.expanded"),
            (cls.DISCLOSURE_MODEL_SOURCE, "pub fn disabled", "accordion.disabled"),
            (cls.DISCLOSURE_MODEL_SOURCE, "pub fn controlled", "accordion.controlled"),
            (cls.DISCLOSURE_MODEL_SOURCE, "pub fn trigger_area", "accordion.trigger_area"),
            (
                cls.DISCLOSURE_OPTIONS_SOURCE,
                "pub fn reduced_motion",
                "accordion.reduced_motion",
            ),
        )
        return cls.for_page_sources("accordion", mappings)

    @classmethod
    def context_menu(cls) -> tuple[PublicOptionRequirement, ...]:
        mappings = (
            ("pub fn anchor", "context_menu.anchor"),
            ("pub fn placement_priority", "context_menu.placement_priority"),
            ("pub fn placement_used", "context_menu.placement_used"),
            ("pub fn min_width", "context_menu.min_width"),
            ("pub fn max_height", "context_menu.max_height"),
        )
        return cls.for_page("context-menu", cls.CONTEXT_MENU_SOURCE, mappings)

    @classmethod
    def diagnostics_list(cls) -> tuple[PublicOptionRequirement, ...]:
        mappings = (
            (cls.DIAGNOSTICS_SOURCE, "pub group_by:", "diagnostics.group_by"),
            (cls.DIAGNOSTICS_SOURCE, "pub sort_by:", "diagnostics.sort_by"),
            (cls.DIAGNOSTICS_SOURCE, "pub severity_filter:", "diagnostics.severity_filter"),
            (
                cls.DIAGNOSTICS_SOURCE,
                "pub wrap_error_navigation:",
                "diagnostics.wrap_error_navigation",
            ),
            (cls.DIAGNOSTICS_SOURCE, "pub virtualization:", "diagnostics.virtualization"),
            (cls.DIAGNOSTICS_ACTIONS_SOURCE, "OpenBulkPreview", "diagnostics.bulk_action"),
            (cls.DIAGNOSTICS_TYPES_SOURCE, "pub fn fix_preview", "diagnostics.fix_preview"),
        )
        return cls.for_page_sources("diagnostics-list", mappings)

    @classmethod
    def drag_and_drop(cls) -> tuple[PublicOptionRequirement, ...]:
        mappings = (
            (cls.DROP_TARGET_SOURCE, "pub fn accepted_tag", "drag.accept_policy"),
            (cls.DROP_TARGET_SOURCE, "pub fn auto_scroll", "drag.autoscroll"),
            (cls.DRAG_SOURCE_SOURCE, "pub fn keyboard_draggable", "drag.keyboard_draggable"),
            (cls.DROP_TARGET_SOURCE, "pub fn indicator_kind", "drag.drop_indicator"),
        )
        return cls.for_page_sources("drag-and-drop", mappings)

    @classmethod
    def empty_state(cls) -> tuple[PublicOptionRequirement, ...]:
        mappings = (
            ("pub fn new", "empty_state.heading"),
            ("pub fn body", "empty_state.body"),
            ("pub fn icon", "empty_state.icon"),
            ("pub fn illustration", "empty_state.illustration"),
            ("pub fn tone", "empty_state.tone"),
            ("pub fn size", "empty_state.size"),
            ("pub fn alignment", "empty_state.alignment"),
            ("pub fn primary_action", "empty_state.actions"),
            ("pub fn secondary_action", "empty_state.actions"),
        )
        return cls.for_page("empty-state", cls.EMPTY_STATE_SOURCE, mappings)

    @classmethod
    def settings_list(cls) -> tuple[PublicOptionRequirement, ...]:
        mappings = (
            (cls.SETTINGS_LIST_SOURCE, "pub fn new", "settings_list.label"),
            (cls.SETTINGS_LIST_SOURCE, "pub const fn density", "settings_list.density"),
            (
                cls.SETTINGS_LIST_SOURCE,
                "pub fn dirty_visualization",
                "settings_list.dirty_visualization",
            ),
            (cls.SETTINGS_LIST_SOURCE, "pub fn query", "settings_list.query"),
            (cls.SETTINGS_LIST_SOURCE, "pub fn section", "settings_list.sections"),
            (cls.SETTINGS_FIELD_SOURCE, "pub fn new", "settings_list.section_label"),
            (
                cls.SETTINGS_FIELD_SOURCE,
                "pub fn description",
                "settings_list.section_description",
            ),
            (cls.SETTINGS_FIELD_SOURCE, "pub fn icon", "settings_list.section_icon"),
            (cls.SETTINGS_FIELD_SOURCE, "pub fn field", "settings_list.field_count"),
            (cls.SETTINGS_FIELD_SOURCE, "pub fn footer", "settings_list.section_footer"),
            (
                cls.SETTINGS_FIELD_SOURCE,
                "pub const fn collapsible",
                "settings_list.section_collapsible",
            ),
            (
                cls.SETTINGS_FIELD_SOURCE,
                "pub const fn default_collapsed",
                "settings_list.default_collapsed",
            ),
            (cls.SETTINGS_FIELD_SOURCE, "pub fn new", "settings_list.field_label"),
            (
                cls.SETTINGS_FIELD_SOURCE,
                "pub fn description",
                "settings_list.field_description",
            ),
            (cls.SETTINGS_CONTROL_SOURCE, "pub const fn kind", "settings_list.control_kind"),
            (cls.SETTINGS_CONTROL_SOURCE, "pub fn new", "settings_list.control_options"),
            (cls.SETTINGS_CONTROL_SOURCE, "pub fn custom", "settings_list.custom_control"),
            (cls.SETTINGS_CONTROL_SOURCE, "pub fn set_value", "settings_list.set_value"),
            (cls.SETTINGS_FIELD_SOURCE, "pub fn reset_to_default", "settings_list.reset"),
        )
        return cls.for_page_sources("settings-list", mappings)
