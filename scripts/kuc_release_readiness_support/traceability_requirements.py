from .root import ROOT


TRACEABILITY_REQUIREMENTS = (
    (
        "14",
        ROOT / "crates/katana-ui-core-storybook/tests/page_contract_materialization.rs",
        ("preview must show only the selected story", "GENERIC_PRESET_LABELS", "Settings"),
    ),
    (
        "15",
        ROOT / "crates/katana-ui-core-storybook/src/visual/visual_interaction_button_tests.rs",
        ("clicked_button_updates_visible_button_body", "settings_update_selected_preview_body", "button_action_hit_rect"),
    ),
    (
        "16",
        ROOT / "crates/katana-ui-core-storybook/tests/context_menu_story_contract.rs",
        ("context_menu_open", "context_menu_opened", "navigation panel is missing"),
    ),
    (
        "17",
        ROOT / "crates/katana-ui-core-storybook/tests/storybook_panel_scroll_contract.rs",
        ("assert_independent_scroll_states", "vertical_scrollbar_visible", "content_height > scroll.viewport_height"),
    ),
    (
        "18",
        ROOT / "crates/katana-ui-core-storybook/src/visual/visual_interaction_button_tests.rs",
        ("clicked_button_updates_visible_button_body", "button_layout_presets_change_button_body_size", "MIN_BUTTON_WIDTH"),
    ),
    (
        "18",
        ROOT / "crates/katana-ui-core/tests/atom_button_variant_contract.rs",
        ("button_atom_variants_default_to_pointer_cursor", "button_layout_label_align_center_is_part_of_core_dto_contract", "UiCursor::Pointer"),
    ),
    (
        "18",
        ROOT / "crates/katana-ui-core-storybook/src/visual/visual_interaction_button_hover_tests.rs",
        ("hover_draws_visible_border_for_all_button_surfaces", "hover_border", "must not use text color"),
    ),
    (
        "18",
        ROOT / "crates/katana-ui-core-storybook/src/visual/visual_interaction_button_center_tests.rs",
        ("button_label_center_uses_measured_text_width", "measure_button_label_width", "centered_label_x_for_test"),
    ),
    (
        "18",
        ROOT / "crates/katana-ui-core-storybook/src/visual/window_interaction/tests/button_operation_tests.rs",
        ("BUTTON_FAMILY_CURSOR_PAGES", "StorybookCursorStyle::PointingHand", "\"menu-button\""),
    ),
    (
        "18",
        ROOT / "crates/katana-ui-core-storybook/src/visual/visual_interaction_menu_button_tests.rs",
        ("menu_button_hover_draws_shared_button_family_border_token", "hover_border", "ThemeSnapshot::dark"),
    ),
    (
        "19",
        ROOT / "crates/katana-ui-core-storybook/src/visual/visual_interaction_tests.rs",
        ("clicked_toggle_updates_visible_row_and_switch_body", "INPUT_PAGE", "SEARCH_PAGE"),
    ),
    (
        "20",
        ROOT / "crates/katana-ui-core-storybook/src/visual/visual_interaction_tests.rs",
        ("SELECT_BOX_PAGE", "SEGMENTED_PAGE", "clicked_operable_pages_update_preview_body"),
    ),
    (
        "21",
        ROOT / "crates/katana-ui-core/tests/atom_button_variant_contract.rs",
        ("UiButtonLayoutPreset", "UiButtonLayoutPatchDto", "custom_layout"),
    ),
    (
        "21",
        ROOT / "crates/katana-ui-core/tests/molecule_models/structured_contract.rs",
        ("line_style", "directory_icon", "toggle_trigger_area"),
    ),
    (
        "22",
        ROOT / "crates/katana-ui-core-storybook/src/visual/visual_interaction_tests.rs",
        ("COLOR_SWATCH_PAGE", "clicked_operable_pages_update_preview_body"),
    ),
    (
        "23",
        ROOT / "crates/katana-ui-core-storybook/src/visual/visual_interaction_tests.rs",
        ("TOOLTIP_PAGE", "POPOVER_PAGE", "clicked_operable_pages_update_preview_body"),
    ),
    (
        "24",
        ROOT / "crates/katana-ui-core-storybook/src/visual/visual_interaction_tests.rs",
        ("ACCORDION_PAGE", "SPLIT_PANE_PAGE", "MODAL_PAGE"),
    ),
    (
        "25",
        ROOT / "crates/katana-ui-core-storybook/src/visual/visual_interaction_tests.rs",
        ("COLOR_PICKER_PAGE", "CODE_DIFF_PAGE", "clicked_operable_pages_update_preview_body"),
    ),
    (
        "26",
        ROOT / "crates/katana-ui-core-storybook/src/visual/visual_interaction_tests.rs",
        ("BADGE_PAGE", "CARD_PAGE", "clicked_operable_pages_update_preview_body"),
    ),
    (
        "27",
        ROOT / "crates/katana-ui-core-storybook/src/visual/visual_interaction_tests.rs",
        ("settings_change_updates_passive_atom_preview_bodies", "THEME_PAGE", "PROGRESS_PAGE"),
    ),
    (
        "28",
        ROOT / "crates/katana-ui-core-storybook/src/catalog/types.rs",
        ("pub fn is_complete", "has_action_contract", "has_preset_contract"),
    ),
    (
        "29",
        ROOT / "openspec/changes/establish-kuc-atoms-molecules-catalog/specs/kuc-storybook-catalog/spec.md",
        ("interactive feedback surface", "all-components card grid", "panel-local scroll"),
    ),
    (
        "31.12",
        ROOT / "crates/katana-ui-core-storybook/tests/legacy_01_24_catalog_contract.rs",
        ("LEGACY_PAGE_COVERAGE", "legacy_01_to_24_each_have_option_action_event_state_preset", "preset_visual_changes"),
    ),
)
LEGACY_DOD_TRACE = {
    "01": ("01-theme-tokens", "legacy-01-theme-panel-theme"),
    "02": ("02-text", "legacy-02-text"),
    "03": ("03-icon", "legacy-03-icon"),
    "04": ("04-loading", "legacy-04-loading-dots"),
    "05": ("05-svg-button", "legacy-05-svg-button"),
    "06": ("06-text-button", "legacy-06-text-button"),
    "07": ("07-icon-text-button", "legacy-07-icon-text-button"),
    "08": ("08-toggle", "legacy-08-toggle"),
    "09": ("09-segmented-toggle", "legacy-09-segmented-toggle"),
    "10": ("10-select-box", "legacy-10-select-box"),
    "11": ("11-color-swatch", "legacy-11-color-swatch"),
    "12": ("12-text-input", "legacy-12-text-input"),
    "13": ("13-search-box", "legacy-13-search-box"),
    "14": ("14-tooltip", "legacy-14-tooltip"),
    "15": ("15-badge", "legacy-15-badge"),
    "16": ("16-key-cap", "legacy-16-key-cap"),
    "17": ("17-card", "legacy-17-card"),
    "18": ("18-accordion", "legacy-18-accordion"),
    "19": ("19-split-pane", "legacy-19-split-pane"),
    "20": ("20-modal-overlay", "legacy-20-modal"),
    "21": ("21-popover", "legacy-21-popover"),
    "22": ("22-rgba-color-picker", "legacy-22-color-picker"),
    "23": ("23-color-picker-parity", "legacy-23-color-picker-parity"),
    "24": ("24-code-diff", "legacy-24-code-diff"),
}
