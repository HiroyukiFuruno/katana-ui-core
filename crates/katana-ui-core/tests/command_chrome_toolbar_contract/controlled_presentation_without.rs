use super::*;

#[test]
fn renderer_accessors_expose_injected_chrome_data_without_host_semantics() {
    let split = SplitAction::new(SplitActionPart::new(), SplitActionPart::new());
    let action = CommandChromeAction::new("command-id", "ホスト注入ラベル")
        .icon(icon())
        .tooltip("注入 tooltip")
        .accessibility_label("注入 accessibility")
        .accelerator(KeyCombo::command_or_control("k"))
        .group_id("editing")
        .split(split.clone());
    let mut toolbar = icon_toolbar().action(action);

    let action = &toolbar.actions()[0];
    assert_eq!("ホスト注入ラベル", action.label_model());
    assert_eq!(Some(&"注入 tooltip".to_string()), action.tooltip_model());
    assert_eq!(
        Some(&"注入 accessibility".to_string()),
        action.accessibility_label_model()
    );
    assert_eq!(Some(&split), action.split_model());
    assert!(format!("{:?}", toolbar.toolbar_options()).contains("editing"));
    assert_eq!(
        vec![CommandChromeToolbarEvent::FocusChanged {
            action_id: "command-id".into(),
        }],
        toolbar.apply_action(CommandChromeToolbarAction::Keyboard {
            input: ToolbarKeyboardInput::Home,
        })
    );
    assert_eq!(Some("command-id".into()), toolbar.focused_action_id_model());
    assert_eq!(
        vec![
            CommandChromeToolbarEvent::AcceleratorTriggered {
                action_id: "command-id".into(),
                combo: KeyCombo::command_or_control("k"),
            },
            CommandChromeToolbarEvent::CommandActivated {
                action_id: "command-id".into(),
            },
        ],
        toolbar.apply_action(CommandChromeToolbarAction::TriggerAccelerator {
            input: katana_ui_core::molecule::toolbar::ToolbarKeyInput::new("k")
                .command_or_control(),
            focus: katana_ui_core::molecule::toolbar::ToolbarFocusState::new("surface"),
        })
    );
}

#[test]
fn controlled_presentation_updates_without_synthesizing_a_command_event() {
    let mut toolbar = CommandChromeToolbar::new().action(CommandChromeAction::new("one", "One"));

    assert!(
        toolbar.synchronize_presentation(CommandChromeToolbarPresentation {
            actions: vec![CommandChromeAction::new("one", "Uno")],
            groups: Vec::new(),
            display_mode: CommandChromeDisplayMode::IconLeading,
            density: Default::default(),
            overflow_strategy: Default::default(),
        })
    );
    assert_eq!(toolbar.actions()[0].label_model(), "Uno");
    assert!(
        !toolbar.synchronize_presentation(CommandChromeToolbarPresentation {
            actions: vec![CommandChromeAction::new("one", "Uno")],
            groups: Vec::new(),
            display_mode: CommandChromeDisplayMode::IconLeading,
            density: Default::default(),
            overflow_strategy: Default::default(),
        })
    );
}

#[test]
fn controlled_presentation_retains_focus_by_opaque_id_across_reordering() {
    let mut toolbar = CommandChromeToolbar::new()
        .action(CommandChromeAction::new("first", "First"))
        .action(CommandChromeAction::new("second", "Second"));
    let _ = toolbar.apply_action(CommandChromeToolbarAction::Keyboard {
        input: ToolbarKeyboardInput::Home,
    });
    assert_eq!(
        toolbar
            .focused_action_id_model()
            .as_ref()
            .map(|id| id.as_str()),
        Some("first")
    );
    let _ = toolbar.apply_action(CommandChromeToolbarAction::Keyboard {
        input: ToolbarKeyboardInput::ArrowRight,
    });
    assert_eq!(
        toolbar
            .focused_action_id_model()
            .as_ref()
            .map(|id| id.as_str()),
        Some("second")
    );
    assert!(
        toolbar.synchronize_presentation(CommandChromeToolbarPresentation {
            actions: vec![
                CommandChromeAction::new("second", "Second"),
                CommandChromeAction::new("first", "First")
            ],
            groups: Vec::new(),
            display_mode: CommandChromeDisplayMode::IconLeading,
            density: Default::default(),
            overflow_strategy: Default::default(),
        })
    );
    assert_eq!(
        toolbar
            .focused_action_id_model()
            .as_ref()
            .map(|id| id.as_str()),
        Some("second")
    );
}

#[test]
fn controlled_presentation_keeps_an_open_dropdown_when_its_opaque_action_id_survives() {
    let dropdown = CommandChromeDropdown::new(CommandChromeDropdownTrigger::Primary)
        .item(CommandChromeDropdownItem::new("one", "One"));
    let mut toolbar = CommandChromeToolbar::new()
        .action(CommandChromeAction::new("format", "Format").dropdown(dropdown.clone()));
    let _ = toolbar.apply_action(CommandChromeToolbarAction::update_dropdown_layout(
        "format",
        CommandChromeDropdownLayout::new(
            Rect::new(0, 0, 24, 20),
            Rect::new(0, 0, 160, 120),
            Size::new(120, 64),
        ),
    ));
    let _ = toolbar.apply_action(CommandChromeToolbarAction::activate("format"));
    assert!(toolbar.open_dropdown_model().is_some());
    assert!(
        toolbar.synchronize_presentation(CommandChromeToolbarPresentation {
            actions: vec![CommandChromeAction::new("format", "Format updated").dropdown(dropdown)],
            groups: Vec::new(),
            display_mode: CommandChromeDisplayMode::IconLeading,
            density: Default::default(),
            overflow_strategy: Default::default(),
        })
    );
    assert_eq!(
        toolbar
            .open_dropdown_model()
            .map(|dropdown| dropdown.action_id().as_str()),
        Some("format")
    );
}
