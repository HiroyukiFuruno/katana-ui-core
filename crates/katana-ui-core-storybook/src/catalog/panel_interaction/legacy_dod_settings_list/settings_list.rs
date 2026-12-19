use super::{
    BeforeAfterReport, SETTINGS_LIST_OPTIONS, SettingsListSettingOption, SettingsMutationReport,
    StoryExample, TypedOptionMutationReport,
};

pub(in super::super) fn settings_mutations(
    examples: &[StoryExample],
) -> Vec<SettingsMutationReport> {
    let Some(example) = examples.iter().find(|it| it.page == "settings-list") else {
        return Vec::new();
    };
    let state_id = example.tree.root().props().state_id.as_str().to_string();
    settings_list_options()
        .into_iter()
        .map(|option| settings_list_report(option, &state_id))
        .collect()
}

pub(super) fn settings_list_report(
    option: SettingsListSettingOption,
    state_id: &str,
) -> SettingsMutationReport {
    let marker = "catalog-settings-list".to_string();
    SettingsMutationReport {
        page: "settings-list".to_string(),
        ui_marker: marker.clone(),
        action: option.action.to_string(),
        event: option.event.to_string(),
        target_state_id: state_id.to_string(),
        option: TypedOptionMutationReport {
            name: option.name.to_string(),
            value_type: option.value_type.to_string(),
            before_value: option.before.to_string(),
            after_value: option.after.to_string(),
        },
        state: BeforeAfterReport {
            before: format!("settings list option:{}={}", option.name, option.before),
            after: format!("settings list option:{}={}", option.name, option.after),
        },
        preview: BeforeAfterReport {
            before: format!("{marker}:preview:{}={}", option.name, option.before),
            after: format!("{marker}:preview:{}={}", option.name, option.after),
        },
    }
}

pub(super) fn settings_list_options() -> Vec<SettingsListSettingOption> {
    SETTINGS_LIST_OPTIONS.to_vec()
}
