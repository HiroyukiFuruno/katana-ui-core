use super::{
    Button, Chip, ChipGroup, ComboBox, DEFAULT_CHIP_WIDTH, EmptyState, FormField, Icon, Input,
    Radio, SearchBox, SelectBox, SettingsControl, SettingsDirtyVisualization, SettingsField,
    SettingsList, Text, TextArea, Toggle, UiCommonProps, UiHostActionSpec, UiInteractivePreset,
    UiNode, UiNodeId, UiNodeKind, UiStateId, UiVariant, density_class, render_color,
    render_section_header, size, state,
};

pub(in super::super) fn render(value: SettingsList) -> UiNode {
    let mut node = UiNode::from_state(
        UiNodeKind::SettingsList,
        value.label.clone(),
        value.state_id.clone(),
    )
    .interaction(state::interaction_state(&value))
    .size(size(value.density))
    .variant(variant(value.dirty_visualization))
    .style_class(density_class(value.density))
    .child(
        SearchBox::new("Settings query")
            .placeholder("Search settings")
            .value(value.query.clone().unwrap_or_default()),
    );
    let visible_sections = value.visible_sections();
    if visible_sections
        .iter()
        .all(|section| section.fields.is_empty())
    {
        return node.child(EmptyState::new("No matching settings").body("No settings match query"));
    }
    for visible in visible_sections {
        node = node.child(render_section_header(visible.section));
        for field in visible.fields {
            node = node.child(render_field(
                &value,
                field,
                value.dirty_field_ids.contains(&field.id),
            ));
        }
        if let Some(footer) = &visible.section.footer {
            node = node.child(Text::new(footer.clone()));
        }
    }
    node
}

pub(super) fn render_field(list: &SettingsList, field: &SettingsField, dirty: bool) -> UiNode {
    let field_id = SettingsList::field_interaction_id(&field.id);
    let mut form = FormField::new(field.label.clone())
        .common(interactive_common())
        .stable_node_id(UiNodeId::new(field_id.clone()))
        .stable_state_id(UiStateId::new(field_id))
        .child(render_control(list, field));
    if list.activation_action_for_field(&field.id).is_some() {
        form = form.host_action(UiHostActionSpec::settings_field_control(
            field.label.clone(),
            field.id.clone(),
        ));
    }
    if let Some(description) = &field.description {
        form = form.child(Text::new(description.clone()));
    }
    if dirty {
        form = form
            .child(Icon::new("dirty-marker"))
            .child(Button::new("Reset"));
    }
    form.into()
}

pub(super) fn render_control(list: &SettingsList, field: &SettingsField) -> UiNode {
    let control_id = SettingsList::control_interaction_id(&field.id);
    let mut node: UiNode = match &field.control {
        SettingsControl::Toggle { checked } => Toggle::new(field.label.clone())
            .stable_state_id(control_id.clone())
            .checked(*checked)
            .into(),
        SettingsControl::Select { options, selected } => render_select(field, options, selected),
        SettingsControl::Combo {
            options,
            query,
            selected,
        } => render_combo(field, options, query, selected),
        SettingsControl::Input { value } => Input::new(field.label.clone())
            .stable_state_id(control_id.clone())
            .value(value.clone())
            .into(),
        SettingsControl::TextArea { value } => TextArea::new(field.label.clone())
            .stable_state_id(control_id.clone())
            .value(value.clone())
            .into(),
        SettingsControl::Number { value, .. } => Input::new(field.label.clone())
            .stable_state_id(control_id.clone())
            .value(value.to_string())
            .into(),
        SettingsControl::Chips { values } => render_chips(field, values),
        SettingsControl::Radio { options, selected } => {
            let label = options
                .iter()
                .find(|option| option.value == *selected)
                .map_or_else(|| field.label.clone(), |option| option.label.clone());
            Radio::new(label).selected(true).into()
        }
        SettingsControl::ColorPicker { color } => render_color(field, color),
        SettingsControl::Custom(node) => node.as_ref().clone(),
    };
    node = node.stable_node_id(SettingsList::control_node_id(&field.id));
    if list.activation_action_for_field(&field.id).is_some() {
        node = node.host_action(UiHostActionSpec::settings_field_control(
            field.label.clone(),
            field.id.clone(),
        ));
    }
    node
}

pub(super) fn render_select(
    field: &SettingsField,
    options: &[super::super::SettingsControlOption],
    selected: &str,
) -> UiNode {
    let mut select = SelectBox::new(field.label.clone()).value(selected.to_owned());
    for option in options {
        select = select.child(Text::new(option.label.clone()));
    }
    select.into()
}

pub(super) fn render_combo(
    field: &SettingsField,
    options: &[super::super::SettingsControlOption],
    query: &str,
    selected: &Option<String>,
) -> UiNode {
    let mut combo = ComboBox::new(field.label.clone()).input_value(query.to_owned());
    if let Some(value) = selected {
        combo = combo.value(value.clone());
    }
    for option in options {
        combo = combo.child(Text::new(option.label.clone()));
    }
    combo.into()
}

pub(super) fn render_chips(field: &SettingsField, values: &[String]) -> UiNode {
    let mut group = ChipGroup::new(field.label.clone());
    for value in values {
        group = group.chip(Chip::new(value.clone()), DEFAULT_CHIP_WIDTH);
    }
    group.into()
}

pub(super) fn variant(value: SettingsDirtyVisualization) -> UiVariant {
    match value {
        SettingsDirtyVisualization::None => UiVariant::Plain,
        SettingsDirtyVisualization::Marker => UiVariant::Outline,
        SettingsDirtyVisualization::Highlight => UiVariant::Filled,
    }
}

pub(super) fn interactive_common() -> UiCommonProps {
    UiInteractivePreset::control().apply_to_common_defaults(UiCommonProps::default())
}
