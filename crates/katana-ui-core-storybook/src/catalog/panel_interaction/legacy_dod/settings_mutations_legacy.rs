use super::{
    BeforeAfterReport, LegacyDodReports, LegacyDodSpec, LegacyUiMarkerReport,
    PresetDifferenceReport, SettingsMutationReport, StoryExample, TypedOptionMutationReport,
    fallback_after, fallback_option, legacy_dod_banner_settings, legacy_dod_card_settings,
    legacy_dod_chip_settings, legacy_dod_closeable_tab_strip_settings,
    legacy_dod_collapsible_panel_settings, legacy_dod_color_picker_settings,
    legacy_dod_command_palette_settings, legacy_dod_context_menu, legacy_dod_diagnostics_settings,
    legacy_dod_drag_settings, legacy_dod_empty_state_settings, legacy_dod_motion_settings,
    legacy_dod_overlay_settings, legacy_dod_scroll_area_settings,
    legacy_dod_search_control_strip_settings, legacy_dod_settings_list,
    legacy_dod_shortcut_settings, legacy_dod_specs, legacy_dod_split_pane_settings,
    legacy_dod_startup_state_settings, legacy_dod_status_bar_settings,
    legacy_dod_text_area_settings, legacy_dod_toast_stack_settings, legacy_dod_toolbar_settings,
    legacy_dod_window_control_settings, option_state_summary, option_value, preset_difference,
    props_with_option, resolved_after_value, spec_for,
};

impl LegacyDodReports {
    pub(crate) fn settings_mutations(examples: &[StoryExample]) -> Vec<SettingsMutationReport> {
        let mut reports: Vec<SettingsMutationReport> =
            examples.iter().map(settings_mutation).collect();
        reports.extend(parity_settings_mutations(examples));
        reports.extend(interaction_settings_mutations(examples));
        reports.extend(panel_settings_mutations(examples));
        reports
    }

    pub(crate) fn ui_markers(examples: &[StoryExample]) -> Vec<LegacyUiMarkerReport> {
        legacy_dod_specs()
            .filter_map(|spec| legacy_example(examples, spec).map(|it| ui_marker(spec, it)))
            .collect()
    }

    pub(crate) fn preset_differences(examples: &[StoryExample]) -> Vec<PresetDifferenceReport> {
        legacy_dod_specs()
            .filter(|spec| legacy_example(examples, spec).is_some())
            .map(preset_difference)
            .collect()
    }
}

pub(super) fn interaction_settings_mutations(
    examples: &[StoryExample],
) -> Vec<SettingsMutationReport> {
    let mut reports = legacy_dod_drag_settings::drag_and_drop_settings_mutations(examples);
    reports.extend(legacy_dod_banner_settings::settings_mutations(examples));
    reports.extend(legacy_dod_context_menu::settings_mutations(examples));
    reports.extend(legacy_dod_card_settings::settings_mutations(examples));
    reports.extend(legacy_dod_chip_settings::settings_mutations(examples));
    reports.extend(legacy_dod_color_picker_settings::settings_mutations(
        examples,
    ));
    reports.extend(legacy_dod_command_palette_settings::settings_mutations(
        examples,
    ));
    reports.extend(legacy_dod_collapsible_panel_settings::settings_mutations(
        examples,
    ));
    reports.extend(legacy_dod_diagnostics_settings::settings_mutations(
        examples,
    ));
    reports.extend(legacy_dod_empty_state_settings::settings_mutations(
        examples,
    ));
    reports.extend(legacy_dod_motion_settings::settings_mutations(examples));
    reports.extend(legacy_dod_overlay_settings::settings_mutations(examples));
    reports.extend(legacy_dod_status_bar_settings::settings_mutations(examples));
    reports
}

pub(super) fn panel_settings_mutations(examples: &[StoryExample]) -> Vec<SettingsMutationReport> {
    let mut reports = legacy_dod_startup_state_settings::settings_mutations(examples);
    reports.extend(legacy_dod_shortcut_settings::settings_mutations(examples));
    reports.extend(legacy_dod_search_control_strip_settings::settings_mutations(examples));
    reports.extend(legacy_dod_scroll_area_settings::settings_mutations(
        examples,
    ));
    reports.extend(legacy_dod_split_pane_settings::settings_mutations(examples));
    reports.extend(legacy_dod_settings_list::settings_mutations(examples));
    reports.extend(legacy_dod_text_area_settings::settings_mutations(examples));
    reports.extend(legacy_dod_toast_stack_settings::settings_mutations(
        examples,
    ));
    reports.extend(legacy_dod_toolbar_settings::settings_mutations(examples));
    reports.extend(legacy_dod_window_control_settings::settings_mutations(
        examples,
    ));
    reports.extend(legacy_dod_closeable_tab_strip_settings::settings_mutations(
        examples,
    ));
    reports
}

pub(super) fn settings_mutation(example: &StoryExample) -> SettingsMutationReport {
    let spec = spec_for(example.page);
    settings_mutation_for_spec(example, spec)
}

pub(super) fn settings_mutation_for_spec(
    example: &StoryExample,
    spec: Option<&LegacyDodSpec>,
) -> SettingsMutationReport {
    let props = example.tree.root().props();
    let option = spec.map_or(fallback_option(example.page), |it| it.option);
    let before = option_value(option, props);
    let value_type = spec.map_or("StorybookOption", |it| it.value_type);
    let after = resolved_after_value(
        option,
        value_type,
        spec.map_or(fallback_after(example.page), |it| it.after),
        &before,
    );
    let after_props = props_with_option(props, option, &after);
    let actual_after = option_value(option, &after_props);
    let marker = ui_marker_name(spec, example.page);
    SettingsMutationReport {
        page: example.page.to_string(),
        ui_marker: marker.clone(),
        action: format!("set_{option}"),
        event: format!("{}_settings_changed", example.page.replace('-', "_")),
        target_state_id: props.state_id.as_str().to_string(),
        option: TypedOptionMutationReport {
            name: option.to_string(),
            value_type: value_type.to_string(),
            before_value: before.clone(),
            after_value: actual_after.clone(),
        },
        state: BeforeAfterReport {
            before: option_state_summary(option, props),
            after: option_state_summary(option, &after_props),
        },
        preview: BeforeAfterReport {
            before: format!("{marker}:preview:{option}={before}"),
            after: format!("{marker}:preview:{option}={actual_after}"),
        },
    }
}

pub(super) fn parity_settings_mutations(examples: &[StoryExample]) -> Vec<SettingsMutationReport> {
    legacy_dod_specs()
        .filter(|it| it.marker == "23-color-picker-parity")
        .filter_map(|spec| {
            legacy_example(examples, spec)
                .map(|example| settings_mutation_for_spec(example, Some(spec)))
        })
        .collect()
}

pub(super) fn ui_marker(spec: &LegacyDodSpec, example: &StoryExample) -> LegacyUiMarkerReport {
    let props = example.tree.root().props();
    let marker = ui_marker_name(Some(spec), example.page);
    LegacyUiMarkerReport {
        page: example.page.to_string(),
        ui_marker: marker.clone(),
        root_kind: format!("{:?}", example.tree.root().kind()),
        state_id: props.state_id.as_str().to_string(),
        preview_marker: format!("{marker}:{}", spec.presets[0]),
    }
}

pub(super) fn legacy_example<'a>(
    examples: &'a [StoryExample],
    spec: &LegacyDodSpec,
) -> Option<&'a StoryExample> {
    examples.iter().find(|it| it.page == spec.page)
}

pub(super) fn ui_marker_name(spec: Option<&LegacyDodSpec>, page: &str) -> String {
    spec.map_or_else(
        || format!("catalog-{page}"),
        |it| format!("legacy-{}", it.marker),
    )
}
