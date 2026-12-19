from __future__ import annotations
from storybook_ui_harness_public_option_model import PublicOptionRequirement
from storybook_ui_harness_public_options_additional import AdditionalPublicOptionRequirements
from storybook_ui_harness_public_options_atoms import AtomPublicOptionRequirements
from storybook_ui_harness_public_options_layout import LayoutPublicOptionRequirements
from storybook_ui_harness_public_options_specialized import (
    SpecializedPublicOptionRequirements,
)


class AllMethods:
    @classmethod
    def all(cls) -> tuple[PublicOptionRequirement, ...]:
        return (
            *AtomPublicOptionRequirements.all(),
            *cls.button_family_common(),
            *cls.selection_family_common(),
            *cls.text_input(),
            *cls.text_area(),
            *cls.workspace_tabs(),
            *AdditionalPublicOptionRequirements.all(),
            *LayoutPublicOptionRequirements.all(),
            *SpecializedPublicOptionRequirements.all(),
        )

    @classmethod
    def button_family_common(cls) -> tuple[PublicOptionRequirement, ...]:
        pages = ("button", "text-button", "svg-button", "icon-text-button")
        mappings = (
            (cls.ATOM_SOURCE, "pub fn new", "label"),
            (cls.ATOM_SOURCE, "pub fn visible", "visible"),
            (cls.ATOM_SOURCE, "pub fn disabled", "disabled"),
            (cls.ATOM_SOURCE, "pub fn focusable", "focusable"),
            (cls.ATOM_SOURCE, "pub fn width", "width"),
            (cls.ATOM_SOURCE, "pub fn height", "height"),
            (cls.COMMON_PROPS_SOURCE, "pub fn border", "border"),
            (cls.ATOM_SOURCE, "pub fn tab_index", "tab-index"),
            (cls.ATOM_SOURCE, "pub fn z_index", "z-index"),
            (cls.ATOM_OPTIONS_SOURCE, "pub fn command", "button.command"),
            (
                cls.ATOM_OPTIONS_SOURCE,
                "pub fn keyboard_activation",
                "button.keyboard_activation",
            ),
            (cls.ATOM_OPTIONS_SOURCE, "pub fn icon_position", "button.icon_position"),
            (cls.ATOM_OPTIONS_SOURCE, "pub fn layout_preset", "button.layout_preset"),
        )
        return cls.for_pages(pages, mappings)

    @classmethod
    def selection_family_common(cls) -> tuple[PublicOptionRequirement, ...]:
        binary_pages = ("checkbox", "radio", "toggle", "segmented-toggle")
        binary_mappings = (
            (cls.ATOM_SOURCE, "pub fn selected", "selected"),
            (cls.ATOM_SOURCE, "pub fn checked", "checked"),
            (cls.ATOM_SOURCE, "pub fn disabled", "disabled"),
            (cls.ACTION_BUILDERS_SOURCE, "pub fn focus", "focus"),
        )
        return (
            *cls.for_pages(binary_pages, binary_mappings),
            *cls.select_box(),
            *cls.selection_list(),
            *cls.menu_button(),
        )

    @classmethod
    def select_box(cls) -> tuple[PublicOptionRequirement, ...]:
        mappings = (
            (cls.SELECTION_CHOICE_SOURCE, "pub fn item", "select.items"),
            (cls.SELECTION_CHOICE_SOURCE, "pub fn open", "interaction.open"),
            (
                cls.SELECTION_CHOICE_SOURCE,
                "pub fn selected_index",
                "interaction.selected_index",
            ),
            (cls.SELECTION_CHOICE_SOURCE, "pub fn placeholder", "placeholder"),
            (cls.SELECTION_CHOICE_SOURCE, "pub fn disabled", "disabled"),
        )
        return cls.for_page("select-box", mappings)

    @classmethod
    def selection_list(cls) -> tuple[PublicOptionRequirement, ...]:
        mappings = (
            (cls.SELECTION_CHOICE_SOURCE, "pub fn item", "selection_list.items"),
            (
                cls.SELECTION_CHOICE_SOURCE,
                "pub fn selected_index",
                "interaction.selected_index",
            ),
            (cls.SELECTION_SOURCE, "pub fn section", "selection_list.section"),
            (cls.SELECTION_SOURCE, "pub fn marker", "selection_list.marker"),
            (cls.SELECTION_SOURCE, "pub fn more_row", "selection_list.more_row"),
        )
        return cls.for_page("selection-list", mappings)

    @classmethod
    def menu_button(cls) -> tuple[PublicOptionRequirement, ...]:
        mappings = (
            (cls.SELECTION_CHOICE_SOURCE, "pub fn item", "menu.items"),
            (cls.SELECTION_CHOICE_SOURCE, "pub fn open", "interaction.open"),
            (cls.SELECTION_CHOICE_SOURCE, "pub fn disabled", "disabled"),
            (cls.SELECTION_CHOICE_SOURCE, "pub fn select_action", "menu.select_action"),
        )
        return cls.for_page("menu-button", mappings)
