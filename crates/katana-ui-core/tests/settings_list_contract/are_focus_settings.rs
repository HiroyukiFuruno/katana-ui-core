use super::*;

#[test]
fn settings_keyboard_hover_focus_and_empty_navigation_are_explicit() {
    let mut list = SettingsList::new("Settings").section(
        SettingsSection::new("appearance", "Appearance")
            .collapsible(true)
            .field(field("theme", SettingsControl::Toggle { checked: true }))
            .field(field(
                "font",
                SettingsControl::Input {
                    value: "Inter".to_string(),
                },
            )),
    );

    assert!(
        list.apply_settings_action(SettingsListAction::KeyboardSection {
            section_id: "appearance".to_string(),
            input: SettingsKeyboardInput::Tab,
        })
        .is_empty()
    );
    assert!(matches!(
        list.apply_settings_action(SettingsListAction::HoverSection {
            section_id: "appearance".to_string(),
            hovered: true,
        })
        .as_slice(),
        [SettingsListEvent::SectionHovered {
            section_id,
            hovered: true
        }] if section_id == "appearance"
    ));
    assert!(matches!(
        list.apply_settings_action(SettingsListAction::HoverField {
            field_id: "theme".to_string(),
            hovered: true,
        })
        .as_slice(),
        [SettingsListEvent::FieldHovered {
            field_id,
            hovered: true
        }] if field_id == "theme"
    ));
    assert!(matches!(
        list.apply_settings_action(SettingsListAction::FocusField {
            field_id: Some("missing".to_string()),
        })
        .as_slice(),
        [SettingsListEvent::FieldFocused { field_id: None }]
    ));
    assert!(matches!(
        list.apply_settings_action(SettingsListAction::KeyboardField {
            field_id: "theme".to_string(),
            input: SettingsKeyboardInput::Tab,
        })
        .as_slice(),
        [SettingsListEvent::FieldFocused {
            field_id: Some(field_id)
        }] if field_id == "font"
    ));

    let mut empty = SettingsList::new("Empty");
    assert!(matches!(
        empty
            .apply_settings_action(SettingsListAction::KeyboardField {
                field_id: "missing".to_string(),
                input: SettingsKeyboardInput::Tab,
            })
            .as_slice(),
        [SettingsListEvent::FieldFocused { field_id: None }]
    ));
    assert!(
        empty
            .apply_settings_action(SettingsListAction::KeyboardField {
                field_id: "missing".to_string(),
                input: SettingsKeyboardInput::Enter,
            })
            .is_empty()
    );
}

#[test]
fn update_focus_and_callback_log_are_stateful_and_typed() {
    let mut list = SettingsList::new("Settings").section(
        SettingsSection::new("general", "General")
            .field(field("toggle", SettingsControl::Toggle { checked: false }))
            .field(field(
                "input",
                SettingsControl::Input {
                    value: "old".to_string(),
                },
            )),
    );

    let changed = list.apply_settings_action(SettingsListAction::UpdateField {
        field_id: "toggle".to_string(),
        value: SettingsValue::Bool(true),
    });
    let focused = list.apply_settings_action(SettingsListAction::FocusField {
        field_id: Some("input".to_string()),
    });
    let next = list.apply_settings_action(SettingsListAction::KeyboardField {
        field_id: "toggle".to_string(),
        input: SettingsKeyboardInput::Tab,
    });

    assert!(matches!(
        changed.as_slice(),
        [SettingsListEvent::FieldChanged { field_id }] if field_id == "toggle"
    ));
    assert!(matches!(
        focused.as_slice(),
        [SettingsListEvent::FieldFocused { field_id }] if field_id.as_deref() == Some("input")
    ));
    assert!(matches!(
        next.as_slice(),
        [SettingsListEvent::FieldFocused { field_id }] if field_id.as_deref() == Some("input")
    ));
    assert_eq!(Some("input"), list.focused_field_id());
    assert_eq!(3, list.callback_log().len());
}

#[test]
fn settings_component_action_handles_query_and_rejects_invalid_routes() {
    let mut list = SettingsList::new("Settings").section(
        SettingsSection::new("general", "General")
            .field(field("toggle", SettingsControl::Toggle { checked: false })),
    );
    let target = list.state_id().clone();

    assert!(
        ComponentAction::apply_action(&mut list, &UiAction::set_value(target.clone(), "toggle"))
            .handled
    );
    assert!(
        !ComponentAction::apply_action(
            &mut list,
            &UiAction::set_value(
                katana_ui_core::render_model::UiStateId::new("other-settings"),
                "ignored",
            )
        )
        .handled
    );
    assert!(
        !ComponentAction::apply_action(
            &mut list,
            &UiAction::set_selected_index(target.clone(), 99)
        )
        .handled
    );
    assert!(
        !ComponentAction::apply_action(&mut list, &UiAction::clear_value(target.clone())).handled
    );
    assert!(!ComponentAction::apply_action(&mut list, &UiAction::focus(target)).handled);
}
