use super::*;

#[test]
fn shortcut_combo_and_cheatsheet_keep_typed_query_and_selection_event() {
    let combo = KeyCombo::new(
        KeyModifiers {
            command: true,
            ..KeyModifiers::default()
        },
        KeyKind::Char('s'),
    );
    let mut sheet =
        ShortcutCheatsheet::new("Shortcuts").group(ShortcutCheatsheetGroup::new("File").item(
            ShortcutCheatsheetItem::new("save", "Save file", combo.clone()),
        ));

    let query = sheet.apply_action(ShortcutCheatsheetAction::SetQuery("Save".to_string()));
    assert_eq!(
        Some(ShortcutCheatsheetEvent::QueryChanged("Save".to_string())),
        query
    );
    assert_eq!(1, sheet.visible_items().len());

    let select = sheet.apply_action(ShortcutCheatsheetAction::SelectShortcut("save".to_string()));
    assert_eq!(
        Some(ShortcutCheatsheetEvent::ShortcutSelected {
            id: "save".to_string(),
            combo: combo.clone()
        }),
        select
    );

    let tree = UiTree::new(sheet);
    assert_eq!(UiNodeKind::ShortcutCheatsheet, tree.root().kind());
    assert_eq!("⌘S", tree.root().children()[0].props().shortcut.combo);
    assert_eq!(
        "Command + S",
        ShortcutCombo::new("Save file", combo).accessibility_text(RuntimePlatform::MacOS)
    );
}

#[test]
fn settings_list_filters_resets_and_collapses_with_typed_events() {
    let field = SettingsField::new(
        "theme",
        "Theme",
        SettingsControl::Select {
            options: Vec::new(),
            selected: "Dark".to_string(),
        },
    )
    .reset_to_default(SettingsValue::Text("Light".to_string()));
    let section = SettingsSection::new("appearance", "Appearance")
        .collapsible(true)
        .field(field);
    let mut list = SettingsList::new("Settings")
        .dirty_visualization(SettingsDirtyVisualization::Marker)
        .section(section);

    assert_eq!(1, list.visible_fields().len());
    let reset = UiAction::clear_value(list.state_id().clone());
    assert!(list.apply_action(&reset).handled);
    assert!(matches!(
        list.last_event(),
        Some(SettingsListEvent::FieldReset { field_id }) if field_id == "theme"
    ));

    let collapse = UiAction::set_selected_index(list.state_id().clone(), 0);
    assert!(list.apply_action(&collapse).handled);
    assert!(matches!(
        list.last_event(),
        Some(SettingsListEvent::SectionCollapsed { section_id, collapsed })
            if section_id == "appearance" && *collapsed
    ));
    assert!(list.visible_fields().is_empty());
}

#[test]
fn sidebar_exposes_width_mode_and_event_contract() {
    let width = ResizableWidth {
        min: 160,
        max: 320,
        current: 240,
        persist_id: "main-sidebar".to_string(),
    };
    let mut sidebar = CollapsibleSidebar::new("Sidebar", width).mode(SidebarMode::Collapsed);
    let resize = UiAction::set_value(sidebar.state_id().clone(), "999");
    assert!(sidebar.apply_action(&resize).handled);
    assert_eq!(320, sidebar.width());
    assert_eq!(
        SidebarEvent::WidthChanged(320, "main-sidebar".to_string()),
        *sidebar.last_event()
    );

    assert_eq!(320, sidebar.width());
}

#[test]
fn window_control_group_and_startup_panel_emit_typed_events() {
    let mut controls =
        WindowControlButtonGroup::new("Window controls").options(WindowControlButtonGroupOptions {
            position: WindowControlsPosition::Trailing,
            visibility: WindowControlVisibility::Always,
            size: WindowControlSize::Compact,
            controls: vec![WindowControlKind::Close, WindowControlKind::Restore],
        });
    let control_events = controls.apply_action(WindowControlButtonGroupAction::Press(
        WindowControlKind::Close,
    ));
    assert_eq!(
        [WindowControlButtonGroupEvent::ControlPressed {
            which: WindowControlKind::Close
        }],
        control_events.as_slice()
    );
    let controls_tree = UiTree::new(controls);
    assert_eq!(
        UiNodeKind::WindowControlButtonGroup,
        controls_tree.root().kind()
    );
    assert_eq!(
        UiVariant::Icon,
        controls_tree.root().children()[0].props().variant
    );

    let mut startup = StartupStatePanel::new("Boot").state(StartupState::error(
        "Could not open workspace",
        true,
        true,
    ));
    assert_eq!("alert", startup.accessibility_role());
    assert!(!startup.state_id().as_str().is_empty());
    assert!(matches!(startup.state_model(), StartupState::Error { .. }));
    assert_eq!("Startup status", startup.live_region_label_model());
    assert_eq!(
        startup.options_model().live_region_label,
        startup.live_region_label_model()
    );
    let retried = startup.apply_action(StartupStatePanelAction::Retry);
    assert_eq!([StartupStatePanelEvent::StartupRetried], retried.as_slice());

    let startup_tree =
        UiTree::new(startup.state(StartupState::loading(Some(40), Some("Booting workspace"))));
    assert_eq!(UiNodeKind::StartupStatePanel, startup_tree.root().kind());
    assert_eq!(40, startup_tree.root().props().progress_percent);
}

#[test]
fn widget_molecules_public_api_exports_app_primitives() {
    let panel = CollapsiblePanel::new(
        "Panel",
        CollapsiblePanelWidth::new(160, 360, 240, 240, Some("panel.width")),
    )
    .mode(PanelMode::Expanded)
    .content(Text::new("Main"));
    let tree = UiTree::new(panel);
    assert_eq!(1, tree.root().children().len());
}
