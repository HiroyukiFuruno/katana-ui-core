use super::{
    BeforeAfterReport, ChipSettingOption, SettingsMutationReport, StoryExample,
    TypedOptionMutationReport,
};

pub(in super::super) fn settings_mutations(
    examples: &[StoryExample],
) -> Vec<SettingsMutationReport> {
    chip_options()
        .into_iter()
        .filter_map(|option| chip_report(examples, option))
        .collect()
}

pub(super) fn chip_report(
    examples: &[StoryExample],
    option: ChipSettingOption,
) -> Option<SettingsMutationReport> {
    let example = examples.iter().find(|it| it.page == option.page)?;
    let state_id = example.tree.root().props().state_id.as_str().to_string();
    let marker = format!("catalog-{}", option.page);
    Some(SettingsMutationReport {
        page: option.page.to_string(),
        ui_marker: marker.clone(),
        action: format!("set_{}", option.name),
        event: option.event.to_string(),
        target_state_id: state_id,
        option: TypedOptionMutationReport {
            name: option.name.to_string(),
            value_type: option.value_type.to_string(),
            before_value: option.before.to_string(),
            after_value: option.after.to_string(),
        },
        state: BeforeAfterReport {
            before: format!(
                "{} option:{}={}",
                option.state_prefix, option.name, option.before
            ),
            after: format!(
                "{} option:{}={}",
                option.state_prefix, option.name, option.after
            ),
        },
        preview: BeforeAfterReport {
            before: format!("{marker}:preview:{}={}", option.name, option.before),
            after: format!("{marker}:preview:{}={}", option.name, option.after),
        },
    })
}

pub(super) fn chip_options() -> Vec<ChipSettingOption> {
    super::chip_options::all_options()
}
