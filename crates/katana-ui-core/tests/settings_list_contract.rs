use katana_ui_core::atom::Text;

use katana_ui_core::component::ComponentAction;

use katana_ui_core::interaction::UiAction;

use katana_ui_core::molecule::SettingsListLayoutMetrics;

use katana_ui_core::molecule::{
    SettingsControl, SettingsControlOption, SettingsDirtyVisualization, SettingsField,
    SettingsKeyboardInput, SettingsList, SettingsListAction, SettingsListDensity,
    SettingsListEvent, SettingsListHitTestInput, SettingsListHitTestResult, SettingsSection,
    SettingsValue,
};

use katana_ui_core::render_model::{UiNode, UiNodeKind, UiSize, UiTree, UiVariant};

#[test]
fn settings_query_child_event_dirty_reset_and_selected_index_are_stateful() {
    let mut list = SettingsList::new("Settings").section(
        SettingsSection::new("general", "General").field(
            field("toggle", SettingsControl::Toggle { checked: false })
                .reset_to_default(SettingsValue::Bool(false)),
        ),
    );

    assert!(matches!(
        list.apply_settings_action(SettingsListAction::SetQuery(Some("toggle".to_string())))
            .as_slice(),
        [SettingsListEvent::QueryChanged(Some(query))] if query == "toggle"
    ));
    assert!(matches!(
        list.apply_settings_action(SettingsListAction::RouteChildEvent {
            field_id: "toggle".to_string(),
            event: "pressed".to_string(),
        })
        .as_slice(),
        [SettingsListEvent::ChildEventRouted { field_id, event }]
            if field_id == "toggle" && event == "pressed"
    ));

    list.apply_settings_action(SettingsListAction::UpdateField {
        field_id: "toggle".to_string(),
        value: SettingsValue::Bool(true),
    });
    assert!(list.dirty_field_ids().contains("toggle"));
    list.apply_settings_action(SettingsListAction::FocusField {
        field_id: Some("toggle".to_string()),
    });
    let dirty_node = UiNode::from(list.clone());
    assert!(dirty_node.props().interaction.has_selection);
    assert_eq!(0, dirty_node.props().interaction.selected_index);

    list.apply_settings_action(SettingsListAction::ResetField {
        field_id: "toggle".to_string(),
    });
    assert!(!list.dirty_field_ids().contains("toggle"));
    assert!(matches!(
        list.apply_settings_action(SettingsListAction::SetQuery(Some(String::new())))
            .as_slice(),
        [SettingsListEvent::QueryChanged(None)]
    ));
}

#[path = "settings_list_contract/contracts_density_dirty.rs"]
mod contracts_density_dirty;

#[path = "settings_list_contract/cover_settings_state.rs"]
mod cover_settings_state;
use cover_settings_state::options;

#[path = "settings_list_contract/ids_field_distinct.rs"]
mod ids_field_distinct;
use ids_field_distinct::field;

#[path = "settings_list_contract/are_focus_settings.rs"]
mod are_focus_settings;
