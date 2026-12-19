from .minimal_manifest import write_leaf_change
from .text import write_text


def write_visual_window_interaction_button_operation_fixture(root):
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/window_interaction/button_operation.rs",
        'fn uses_clickable_preview_cursor(page: &str) { page == "menu-button"; }\n',
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/window_interaction/tests/button_operation_tests.rs",
        'const BUTTON_FAMILY_CURSOR_PAGES: &[&str] = &["button", "menu-button"];\n'
        "fn button_variant_hover_uses_pointer_cursor() {"
        "StorybookCursorStyle::PointingHand;"
        "}\n",
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/window_interaction/state_store.rs",
        "struct StorybookScreenStateKey { component_id: &'static str, preset_index: usize, instance_id: &'static str }\n"
        "fn save_instance() {}\n"
        "fn restore_instance() {}\n"
        "fn screen_state_store_keeps_page_and_preset_state_separate() {}\n"
        "fn screen_state_store_keeps_non_input_component_instances_separate() {}\n"
        "fn screen_state_store_keeps_selection_component_instances_separate() {}\n"
        "fn x() { TabsScreenAction::AddTab; SelectionScreenAction::ComboFilter; }\n"
        "fn screen_state_store_removes_default_state_for_page_preset_key_only() {}\n",
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/window_interaction/state_store_tests.rs",
        "fn every_required_page_keeps_screen_state_instances_separate() {\n"
        "    StoryRequirements::required_pages();\n"
        "    store.save_instance(page, 0, \"primary\", primary.clone());\n"
        "    store.restore_instance(page, 0, \"secondary\");\n"
        "}\n"
        "fn screen_state_store_removes_default_instance_key_only_for_required_pages() {}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/window_interaction/tests/required_page_tests.rs",
        "fn every_required_page_has_screen_action_and_settings_paths() {"
        "for page in StoryRequirements::required_pages() {"
        "StorybookInteractionSpec::for_page(page);"
        "preview_detail::component_action_hit_rect(page);"
        "click_rect();"
        "}}"
        "fn every_required_page_click_repaints_component_body() {"
        "component_body_pixel_diff();"
        "}"
        "fn every_required_page_setting_repaints_component_body() {}"
        "fn every_required_page_preset_tab_repaints_component_body() {}"
        "fn every_required_page_keeps_action_state_separate_from_other_pages() {}"
        "fn every_required_page_keeps_window_interaction_instances_separate() {}"
        "fn every_required_page_keeps_settings_state_separate_from_other_pages() {}"
        "fn every_required_page_keeps_action_and_settings_state_separate_between_presets() {"
        "other_preset_for(page, original_preset_index, stored_preset_index);"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/window_interaction/tests/preview_action_tests.rs",
        "fn side_menu_window_interaction_selects_route_and_repaints() {\n"
        "    \"side-menu\";\n"
        "    side_menu_select;\n"
        "    select_box_selected;\n"
        "    route=1 focus=1;\n"
        "    pixel_diff(&before, &after);\n"
        "}\n",
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/catalog/story_paths_atoms.rs",
        'const PATHS: &[StoryPath] = &[StoryPath { page: "text" }, StoryPath { page: "button" }];\n',
    )
    write_text(
        root / "openspec/changes/establish-kuc-atoms-molecules-catalog/storybook-menu-change-split.md",
        "- `draw_page` page 別描画あり: 2\n"
        "- `draw_page` page 別描画未作成: 0\n"
        "\n"
        "| group | menu page | leaf change | input | status |\n"
        "| --- | --- | --- | --- | --- |\n"
        "| Atoms | `text` | `storybook-page-text` | test | page別描画あり |\n"
        "| Atoms | `button` | `storybook-page-button` | test | page別描画あり |\n",
    )
    write_text(
        root / "openspec/changes/establish-kuc-atoms-molecules-catalog/storybook-menu-priority-order.md",
        "| priority | menu page | leaf change | reason |\n"
        "| --- | --- | --- | --- |\n"
        "| SB-001 | `text` | `storybook-page-text` | test |\n"
        "| SB-002 | `button` | `storybook-page-button` | test |\n",
    )
    write_leaf_change(root, "storybook-page-text")
    write_leaf_change(root, "storybook-page-button")


def option_contract_source(option_arm: str) -> str:
    return (
        "struct StorybookUiOptionContract;\n"
        "impl StorybookUiOptionContract { fn new(_: &str, _: &str, _: &str) -> Self { Self } }\n"
        "fn options_for_page(page: &str) { match page { "
        '"text" => &TEXT_OPTIONS, '
        f"{option_arm} _ => &[] }} }}\n"
        "const TEXT_OPTIONS: [StorybookUiOptionContract; 4] = ["
        'StorybookUiOptionContract::new("a", "0", "1"),'
        'StorybookUiOptionContract::new("b", "0", "1"),'
        'StorybookUiOptionContract::new("c", "0", "1"),'
        'StorybookUiOptionContract::new("d", "0", "1"),];\n'
        "const BUTTON_OPTIONS: [StorybookUiOptionContract; 4] = ["
        'StorybookUiOptionContract::new("a", "0", "1"),'
        'StorybookUiOptionContract::new("b", "0", "1"),'
        'StorybookUiOptionContract::new("c", "0", "1"),'
        'StorybookUiOptionContract::new("d", "0", "1"),];\n'
    )
