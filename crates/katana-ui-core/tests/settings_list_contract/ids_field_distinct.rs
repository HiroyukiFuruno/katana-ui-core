use super::*;

#[test]
fn typed_controls_render_with_distinct_child_state_ids() {
    let list = SettingsList::new("Settings").section(
        SettingsSection::new("general", "General")
            .field(field("toggle", SettingsControl::Toggle { checked: true }))
            .field(field(
                "select",
                SettingsControl::Select {
                    options: options(),
                    selected: "dark".to_string(),
                },
            ))
            .field(field(
                "combo",
                SettingsControl::Combo {
                    options: options(),
                    query: "da".to_string(),
                    selected: Some("dark".to_string()),
                },
            ))
            .field(field(
                "input",
                SettingsControl::Input {
                    value: "katana".to_string(),
                },
            ))
            .field(field(
                "text-area",
                SettingsControl::TextArea {
                    value: "日本語\nEnglish".to_string(),
                },
            ))
            .field(field(
                "number",
                SettingsControl::Number {
                    value: 24,
                    min: 0,
                    max: 100,
                },
            ))
            .field(field(
                "chips",
                SettingsControl::Chips {
                    values: vec!["lint".to_string(), "format".to_string()],
                },
            ))
            .field(field(
                "radio",
                SettingsControl::Radio {
                    options: options(),
                    selected: "light".to_string(),
                },
            ))
            .field(field(
                "color",
                SettingsControl::ColorPicker {
                    color: SettingsValue::Color {
                        red: 64,
                        green: 128,
                        blue: 255,
                        alpha: 255,
                    },
                },
            ))
            .field(field(
                "custom",
                SettingsControl::custom(Text::new("custom subtree")),
            )),
    );

    let tree = UiTree::new(list);
    assert_eq!(UiNodeKind::SettingsList, tree.root().kind());
    assert!(
        tree.root()
            .children()
            .iter()
            .any(|it| it.kind() == UiNodeKind::SearchBox)
    );
    assert!(
        tree.root()
            .children()
            .iter()
            .any(|it| it.kind() == UiNodeKind::FormField)
    );
    assert!(all_state_ids_are_distinct(&tree));
}

#[test]
fn query_matches_section_label_and_field_description() {
    let section = SettingsSection::new("editor", "Editor")
        .description("Text behavior")
        .field(
            field(
                "font",
                SettingsControl::Input {
                    value: "body".to_string(),
                },
            )
            .description("Typography role"),
        )
        .field(field("wrap", SettingsControl::Toggle { checked: true }));
    let by_section = SettingsList::new("Settings")
        .query("editor")
        .section(section.clone());
    let by_description = SettingsList::new("Settings")
        .query("typography")
        .section(section);

    assert_eq!(2, by_section.visible_fields().len());
    assert_eq!(1, by_description.visible_fields().len());
    assert_eq!("font", by_description.visible_fields()[0].id);
}

#[test]
fn field_update_convenience_api_emits_the_same_typed_event() {
    let mut list = SettingsList::new("Settings").section(
        SettingsSection::new("general", "General")
            .field(field("toggle", SettingsControl::Toggle { checked: false })),
    );

    let events = list.apply_field_update("toggle", SettingsValue::Bool(true));

    assert!(matches!(
        events.as_slice(),
        [SettingsListEvent::FieldChanged { field_id }] if field_id == "toggle"
    ));
}

pub(super) fn field(id: &str, control: SettingsControl) -> SettingsField {
    SettingsField::new(id, id, control)
}

pub(super) fn all_state_ids_are_distinct(tree: &UiTree) -> bool {
    let mut ids = Vec::new();
    collect_ids(tree.root(), &mut ids);
    let unique: std::collections::BTreeSet<&str> = ids
        .iter()
        .map(katana_ui_core::render_model::UiStateId::as_str)
        .collect();
    ids.len() == unique.len()
}

pub(super) fn collect_ids(
    node: &katana_ui_core::render_model::UiNode,
    ids: &mut Vec<katana_ui_core::render_model::UiStateId>,
) {
    ids.push(node.props().state_id.clone());
    for child in node.children() {
        collect_ids(child, ids);
    }
}
