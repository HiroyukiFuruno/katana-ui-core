use super::*;

#[test]
fn settings_render_and_missing_updates_cover_optional_control_boundaries() {
    let mut list = SettingsList::new("Settings").section(
        SettingsSection::new("general", "General")
            .field(field(
                "combo-none",
                SettingsControl::Combo {
                    options: options(),
                    query: String::new(),
                    selected: None,
                },
            ))
            .field(field(
                "radio-match",
                SettingsControl::Radio {
                    options: options(),
                    selected: "dark".to_string(),
                },
            ))
            .field(field(
                "radio-missing",
                SettingsControl::Radio {
                    options: options(),
                    selected: "missing".to_string(),
                },
            ))
            .field(field(
                "no-default",
                SettingsControl::Input {
                    value: "value".to_string(),
                },
            )),
    );
    let node = UiNode::from(list.clone());
    assert_eq!(UiNodeKind::SettingsList, node.kind());

    assert_eq!(
        vec![SettingsListEvent::FieldChanged {
            field_id: "missing".to_string(),
        }],
        list.apply_settings_action(SettingsListAction::UpdateField {
            field_id: "missing".to_string(),
            value: SettingsValue::Text("ignored".to_string()),
        })
    );
    assert_eq!(
        vec![SettingsListEvent::FieldReset {
            field_id: "missing".to_string(),
        }],
        list.apply_settings_action(SettingsListAction::ResetField {
            field_id: "missing".to_string(),
        })
    );
    assert_eq!(
        vec![SettingsListEvent::FieldReset {
            field_id: "no-default".to_string(),
        }],
        list.apply_settings_action(SettingsListAction::ResetField {
            field_id: "no-default".to_string(),
        })
    );
}

#[test]
fn collapse_reset_and_dirty_state_emit_typed_events() {
    let field = field(
        "theme",
        SettingsControl::Select {
            options: options(),
            selected: "dark".to_string(),
        },
    )
    .reset_to_default(SettingsValue::Text("light".to_string()));
    let mut list = SettingsList::new("Settings").section(
        SettingsSection::new("appearance", "Appearance")
            .collapsible(true)
            .default_collapsed(true)
            .field(field),
    );

    assert!(list.collapsed_section_ids().contains("appearance"));
    let open = list.apply_settings_action(SettingsListAction::KeyboardSection {
        section_id: "appearance".to_string(),
        input: SettingsKeyboardInput::Enter,
    });
    let reset = list.apply_settings_action(SettingsListAction::ResetField {
        field_id: "theme".to_string(),
    });

    assert!(matches!(
        open.as_slice(),
        [SettingsListEvent::SectionCollapsed { section_id, collapsed }]
            if section_id == "appearance" && !collapsed
    ));
    assert!(matches!(
        reset.as_slice(),
        [SettingsListEvent::FieldReset { field_id }] if field_id == "theme"
    ));
    assert!(!list.dirty_field_ids().contains("theme"));
}

#[test]
fn settings_layout_metrics_cover_footer_choice_toggle_and_custom_controls() {
    let metrics = SettingsListLayoutMetrics::default();
    let radio = SettingsControl::Radio {
        options: options(),
        selected: "dark".to_string(),
    };
    let toggle = SettingsControl::Toggle { checked: true };
    let custom = SettingsControl::custom(Text::new("Custom"));

    assert_eq!(22, metrics.footer_height());
    assert_eq!(8, metrics.child_indent());
    assert_eq!(112, metrics.field_label_width());
    assert_eq!(132, metrics.choice_control_width());
    assert_eq!(48, metrics.control_width(&toggle));
    assert_eq!(132, metrics.control_width(&radio));
    assert_eq!(132, metrics.control_width(&custom));
}

#[test]
fn zero_query_result_renders_empty_state_with_distinct_state() {
    let list = SettingsList::new("Settings").query("missing").section(
        SettingsSection::new("general", "General")
            .field(field("theme", SettingsControl::Toggle { checked: true })),
    );
    let tree = UiTree::new(list);
    let empty = tree
        .root()
        .children()
        .iter()
        .find(|it| it.kind() == UiNodeKind::EmptyState);

    assert!(empty.is_some());
    assert!(empty.is_some_and(|it| it.props().state_id != tree.root().props().state_id));
}

pub(super) fn options() -> Vec<SettingsControlOption> {
    vec![
        SettingsControlOption::new("light", "Light"),
        SettingsControlOption::new("dark", "Dark"),
    ]
}
