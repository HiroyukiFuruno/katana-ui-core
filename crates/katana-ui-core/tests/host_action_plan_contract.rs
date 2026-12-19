use katana_ui_core::atom::{Button, Checkbox, ImageSurface, Input, Text};

use katana_ui_core::layout::{Column, Row, Stack};

use katana_ui_core::molecule::{
    Accordion, ContextMenu, ContextMenuItem, ContextMenuItemKind, Toolbar,
};

use katana_ui_core::render_model::{
    UI_DISCLOSURE_TOGGLE_ACTION_ID, UI_IMAGE_HIGHLIGHT_ACTION_ID, UI_LINK_OPEN_ACTION_ID,
    UI_SETTINGS_FIELD_ACTIVATE_ACTION_ID, UI_SETTINGS_SECTION_TOGGLE_ACTION_ID,
    UI_TASK_TOGGLE_ACTION_ID, UI_TREE_ROW_ACTION_ID, UiContextMenuItem, UiContextMenuItemKind,
    UiContextMenuProps, UiHostActionKind, UiHostActionPlan, UiHostActionSpec,
    UiImageSurfaceHighlight, UiNode, UiNodeKind, UiRect, UiSlotActionSpec, UiSlotPlacement,
    UiSlotSpec, UiTaskMarker, UiTextEntryProps, UiTextSpan, UiTextSpanAction, UiTextSpanStyle,
    UiTree, UiTreeRowActionKind,
};

const APP_TOOLBAR_COPY: &str = "app.toolbar.copy";

const APP_SEARCH_CLEAR: &str = "app.search.clear";

const UI_SURFACE_PRIMARY: &str = "ui.surface.primary";

const UI_SURFACE_FIT: &str = "ui.surface.fit";

const UI_SURFACE_ZOOM_IN: &str = "ui.surface.zoom_in";

const UI_SURFACE_SECONDARY_FIT: &str = "ui.surface.secondary_fit";

const UI_SURFACE_SECONDARY_ZOOM: &str = "ui.surface.secondary_zoom";

const UI_SURFACE_FULLSCREEN: &str = "ui.surface.fullscreen";

const MENU_COPY: &str = "menu.copy";

const MENU_TABLE: &str = "menu.table";

const MENU_WRAP: &str = "menu.wrap";

const MENU_DISABLED: &str = "menu.disabled";

#[test]
fn typed_host_action_accessors_reject_wrong_ids_payloads_and_text_contracts() {
    let field = UiHostActionPlan::new(
        "settings".into(),
        UiHostActionSpec::settings_field_control("Theme", "theme"),
    );
    assert_eq!(
        Some("theme"),
        field
            .settings_field_control_target()
            .as_ref()
            .map(|target| target.field_id.as_str())
    );
    let mut wrong_field_id = field.clone();
    wrong_field_id.action_id = "settings.wrong".to_string();
    assert!(wrong_field_id.settings_field_control_target().is_none());
    let wrong_field_payload = UiHostActionPlan::new(
        "settings".into(),
        UiHostActionSpec::command(UI_SETTINGS_FIELD_ACTIVATE_ACTION_ID, "Theme"),
    );
    assert!(
        wrong_field_payload
            .settings_field_control_target()
            .is_none()
    );

    let section = UiHostActionPlan::new(
        "settings".into(),
        UiHostActionSpec::settings_section_toggle("Appearance", "appearance"),
    );
    assert_eq!(
        Some("appearance"),
        section
            .settings_section_toggle_target()
            .as_ref()
            .map(|target| target.section_id.as_str())
    );
    let mut wrong_section_id = section.clone();
    wrong_section_id.action_id = "settings.wrong".to_string();
    assert!(wrong_section_id.settings_section_toggle_target().is_none());
    let wrong_section_payload = UiHostActionPlan::new(
        "settings".into(),
        UiHostActionSpec::command(UI_SETTINGS_SECTION_TOGGLE_ACTION_ID, "Appearance"),
    );
    assert!(
        wrong_section_payload
            .settings_section_toggle_target()
            .is_none()
    );

    let tree_row = UiHostActionPlan::new(
        "tree".into(),
        UiHostActionSpec::tree_row("README", "readme", UiTreeRowActionKind::Select),
    );
    assert_eq!(
        Some("readme"),
        tree_row
            .tree_row_action_target()
            .as_ref()
            .map(|target| target.node_id.as_str())
    );
    let wrong_tree_payload = UiHostActionPlan::new(
        "tree".into(),
        UiHostActionSpec::command(UI_TREE_ROW_ACTION_ID, "README"),
    );
    assert!(wrong_tree_payload.tree_row_action_target().is_none());
    let mut wrong_tree_id = tree_row.clone();
    wrong_tree_id.action_id = "tree.wrong".to_string();
    assert!(wrong_tree_id.tree_row_action_target().is_none());

    let empty_link = UiHostActionPlan::new(
        "text".into(),
        UiHostActionSpec::command(UI_LINK_OPEN_ACTION_ID, "Empty link"),
    );
    assert!(empty_link.text_span_action().is_none());
    let invalid_accordion = UiHostActionPlan::new(
        "accordion".into(),
        UiHostActionSpec::command(UI_DISCLOSURE_TOGGLE_ACTION_ID, "Invalid")
            .payload("open=invalid"),
    );
    assert!(invalid_accordion.text_span_action().is_none());
    let unknown = UiHostActionPlan::new(
        "text".into(),
        UiHostActionSpec::command("ui.unknown", "Unknown"),
    );
    assert!(unknown.text_span_action().is_none());
    assert!(
        UiTextSpanAction::OpenLink {
            target: "https://example.test".to_string(),
        }
        .accordion_toggle_action()
        .is_none()
    );
}

#[path = "host_action_plan_contract/node_surface_task.rs"]
mod node_surface_task;

#[path = "host_action_plan_contract/host_action_actions.rs"]
mod host_action_actions;
use host_action_actions::has_disabled;

#[path = "host_action_plan_contract/action_enabled_host.rs"]
mod action_enabled_host;
use action_enabled_host::has_enabled_kind;
