from .fixtures import write_text


def write_option_registry(base):
    write_text(
        base / "mod.rs",
        "mod visual_interaction_toolbar_options_tests;\n"
        "mod visual_interaction_text_entry_options_tests;\n"
        "mod visual_interaction_surface_options_tests;\n"
        "mod visual_interaction_foundation_options_tests;\n"
        "mod visual_interaction_foundation_extra_options_tests;\n"
        "mod visual_interaction_skeleton_options_tests;\n"
        "mod visual_interaction_split_pane_options_tests;\n"
        "mod visual_interaction_layout_options_tests;\n"
        "mod visual_interaction_primitive_options_tests;\n"
        "mod visual_interaction_binary_choice_options_tests;\n"
        "mod visual_interaction_banner_options_tests;\n"
        "mod visual_interaction_feedback_options_tests;\n"
        "mod visual_interaction_collection_options_tests;\n"
        "mod visual_interaction_navigation_options_tests;\n"
        "mod visual_interaction_overlay_options_tests;\n"
        "mod visual_interaction_settings_list_options_tests;\n"
        "mod visual_interaction_color_picker_options_tests;\n"
        "mod visual_interaction_virtualization_options_tests;\n"
        "mod visual_interaction_search_control_options_tests;\n"
        "mod visual_interaction_status_bar_options_tests;\n"
        "mod visual_interaction_chip_options_tests;\n"
        "mod visual_interaction_chip_family_options_tests;\n"
        "mod visual_interaction_icon_options_tests;\n"
        "mod visual_interaction_closeable_tab_strip_options_tests;\n"
        "mod visual_interaction_tabs_options_tests;\n"
        "mod visual_interaction_command_palette_options_tests;\n"
        "mod visual_interaction_shortcut_cheatsheet_options_tests;\n"
        "mod visual_interaction_runtime_options_tests;\n"
        "mod visual_interaction_runtime_structured_options_tests;\n"
        "mod visual_interaction_live_component_options_tests;\n"
        "mod visual_interaction_diagnostics_list_options_tests;\n"
        "mod visual_interaction_selection_options_tests;\n",
    )
