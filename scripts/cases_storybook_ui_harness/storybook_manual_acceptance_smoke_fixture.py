from .minimal_manifest import write_minimal_manifest
from .text import write_text
from .visual_window_interaction_button_operation_fixture import option_contract_source


def write_storybook_manual_acceptance_smoke_fixture(root, option_arm):
    write_text(
        root / "Justfile",
        "storybook-manual-acceptance-smoke:\n"
        "    cargo run --release -p katana-ui-core-storybook --bin "
        "katana-ui-core-storybook --locked -- --headless-interaction-audit\n"
        "    PYTHONPATH=scripts python3 scripts/storybook_manual_acceptance_smoke.py\n"
        "storybook-regression: cargo-test storybook-check storybook-smoke storybook-manual-acceptance-smoke storybook-interaction-smoke storybook-requirement-gate\n",
    )
    write_text(
        root / "scripts/storybook_manual_acceptance_queue.py",
        "from pathlib import Path\n"
        "def manual_acceptance_queue(manifest: Path):\n"
        "    return [{\n"
        '        "page": "progress-bar",\n'
        '        "command": "rtk cargo run --release -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- --open-window progress-bar",\n'
        '        "smoke_command": "rtk cargo run --release -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- --open-window 48 progress-bar",\n'
        '        "minimum_observation_frames": 48,\n'
        '        "acceptance_checks": ["progress_preview_click", "progress_timed_tick", "progress_timed_cycle", "progress_indeterminate_segment_motion"],\n'
        '        "acceptance_observations": acceptance_observations("progress-bar"),\n'
        "    }]\n"
        "def acceptance_observations(page: str):\n"
        "    return ['meter advances from 65% to 82%', 'meter cycles back to 0% after max']\n",
    )
    write_text(root / "scripts/test_storybook_manual_acceptance_queue.py", "# fixture\n")
    write_text(
        root / "scripts/storybook_manual_acceptance_smoke.py",
        'EVIDENCE_PATH = "target/storybook-manual-acceptance-evidence.json"\n'
        "def manual_acceptance_evidence_report(manifest, audit):\n"
        "    entry = {'command': 'open', 'smoke_command': 'smoke', 'minimum_observation_frames': 48}\n"
        "    return [{\n"
        '        "command": entry.get("command"),\n'
        '        "smoke_command": entry.get("smoke_command"),\n'
        '        "minimum_observation_frames": entry.get("minimum_observation_frames"),\n'
        "    }]\n"
        "def write_evidence_report(manifest, audit, evidence):\n"
        "    return manual_acceptance_evidence_report(manifest, audit)\n",
    )
    write_text(root / "scripts/test_storybook_manual_acceptance_smoke.py", "# fixture\n")
    write_text(
        root / "docs/storybook-77ui-deep-audit-ledger.md",
        "## UI: progress-bar\n"
        "target/manual-ui-probe/native-matrix-expanded-v3/summary.json\n"
        "progress_preview_click\n"
        "progress_timed_tick\n"
        "progress_timed_cycle\n"
        "progress_bar_timed_tick_advances_via_core_progress_action\n"
        "progress_bar_timed_tick_cycles_after_reaching_maximum\n"
        "progress_bar_live_audit_reports_timed_tick_progress_contract\n"
        "progress_bar_live_audit_reports_timed_cycle_after_maximum\n"
        "progress_bar_live_audit_reports_indeterminate_segment_motion\n"
        "progress_bar_indeterminate_segment_moves_on_runtime_tick\n"
        "progress_bar_window_runtime_tick_repaints_meter_body\n"
        "progress_bar_window_runtime_tick_cycles_after_maximum\n"
        "progress_bar_dedicated_render_uses_core_progress_bar_public_api\n",
    )
    write_text(
        root / "docs/storybook-77ui-repair-plan.md",
        "## UI: progress-bar\n"
        "rtk cargo run --release -p katana-ui-core-storybook --bin "
        "katana-ui-core-storybook --locked -- --open-window progress-bar\n"
        "rtk just storybook-manual-acceptance-smoke\n"
        "rtk cargo run --release -p katana-ui-core-storybook --bin "
        "katana-ui-core-storybook --locked -- --open-window 48 progress-bar\n",
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/requirements.rs",
        'const REQUIRED_PAGES: &[&str] = &["text", "button"];\nconst MIN_SINGLE_NODE: usize = 1;\n',
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/catalog/preset_labels.rs",
        'fn for_page(page: &str) { match page { "text" => &["a","b","c","d"], "button" => &["a","b","c","d"], _ => &[] } }\n',
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/storybook_ui_option_contract.rs",
        option_contract_source(option_arm),
    )
    write_minimal_manifest(root, pages=("text", "button"))
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/inspector_rows.rs",
        "fn x() { storybook_ui_option_contract::settings_rows_for(); }\n",
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/mod.rs",
        "mod visual_inspector_option_contract_tests;\n"
        "mod visual_inspector_button_preset_tests;\n"
        "mod visual_inspector_preset_follow_tests;\n"
        "mod visual_inspector_text_entry_preset_tests;\n"
        "mod visual_inspector_fallback_status_tests;\n"
        "mod visual_preset_tab_scroll_tests;\n"
        "mod visual_interaction_button_instance_tests;\n"
        "mod visual_interaction_binary_choice_state_tests;\n"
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
        "mod visual_interaction_toolbar_options_tests;\n"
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
        "mod visual_interaction_selection_instance_tests;\n"
        "mod visual_interaction_selection_list_preset_tests;\n"
        "mod visual_interaction_menu_tests;\n"
        "mod visual_interaction_side_menu_tests;\n"
        "mod visual_interaction_tree_view_tests;\n"
        "mod visual_interaction_context_menu_tests;\n"
        "mod visual_interaction_selection_options_tests;\n"
        "mod visual_interaction_command_palette_options_tests;\n"
        "mod visual_interaction_shortcut_cheatsheet_options_tests;\n"
        "mod panel_in_panel_state_tests;\n"
        "mod visual_interaction_runtime_options_tests;\n"
        "mod visual_interaction_runtime_structured_options_tests;\n"
        "mod visual_interaction_live_component_options_tests;\n"
        "mod visual_interaction_dynamic_array_editor_state_tests;\n"
        "mod visual_interaction_diagnostics_list_options_tests;\n"
        "mod visual_interaction_drag_and_drop_state_tests;\n"
        "mod visual_interaction_text_input_state_tests;\n"
        "mod visual_interaction_text_area_state_tests;\n"
        "mod visual_interaction_breadcrumb_state_tests;\n"
        "mod visual_interaction_status_bar_state_tests;\n"
        "mod visual_interaction_toolbar_state_tests;\n"
        "mod visual_interaction_tabs_state_tests;\n"
        "mod visual_interaction_closeable_tab_strip_state_tests;\n"
        "mod visual_interaction_closeable_tab_strip_context_support;\n"
        "mod visual_interaction_closeable_tab_strip_context_tests;\n"
        "mod visual_interaction_toggle_state_tests;\n"
        "mod visual_interaction_segmented_toggle_state_tests;\n",
    )
