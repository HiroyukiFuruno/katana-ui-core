use super::*;

#[test]
fn icon_only_rejects_missing_svg_and_accessible_name_without_label_fallback() {
    let mut toolbar = CommandChromeToolbar::new()
        .display_mode(CommandChromeDisplayMode::IconOnly)
        .action(CommandChromeAction::new("bold", "Bold"))
        .action(CommandChromeAction::new("italic", "Italic").icon(empty_icon()));

    assert_eq!(
        vec![
            CommandChromeContractViolation::MissingIconOnlyIcon {
                action_id: "bold".into(),
            },
            CommandChromeContractViolation::MissingIconOnlyAccessibleName {
                action_id: "bold".into(),
            },
            CommandChromeContractViolation::MissingIconOnlyIcon {
                action_id: "italic".into(),
            },
            CommandChromeContractViolation::MissingIconOnlyAccessibleName {
                action_id: "italic".into(),
            },
        ],
        toolbar.validate()
    );
    assert!(
        toolbar
            .apply_action(CommandChromeToolbarAction::activate("bold"))
            .is_empty()
    );
}

#[test]
fn host_icon_is_preserved_and_activation_emits_only_generic_action_id() {
    let icon = icon();
    let mut toolbar = icon_toolbar().action(
        CommandChromeAction::new("bold", "Bold")
            .icon(icon.clone())
            .tooltip("Bold"),
    );

    assert_eq!(Some(&icon), toolbar.actions()[0].icon_model());
    assert_eq!(
        vec![CommandChromeToolbarEvent::CommandActivated {
            action_id: "bold".into(),
        }],
        toolbar.apply_action(CommandChromeToolbarAction::activate("bold"))
    );
}

#[test]
fn trailing_icon_press_and_overflow_routes_retain_toolbar_semantics() {
    let mut toolbar = CommandChromeToolbar::new()
        .display_mode(CommandChromeDisplayMode::IconTrailing)
        .action(CommandChromeAction::new("run", "Run"));

    assert!(format!("{:?}", toolbar.toolbar_options()).contains("IconTrailing"));
    assert_eq!(
        vec![CommandChromeToolbarEvent::CommandActivated {
            action_id: "run".into(),
        }],
        toolbar.apply_action(CommandChromeToolbarAction::Press {
            action_id: "run".into(),
        })
    );
    assert_eq!(
        vec![CommandChromeToolbarEvent::OverflowOpened],
        toolbar.apply_action(CommandChromeToolbarAction::OpenOverflow)
    );
}

#[test]
fn command_chrome_delegates_overflow_priority_to_existing_toolbar_planner() {
    let toolbar = icon_toolbar()
        .overflow_strategy(ToolbarStrategy::Menu)
        .action(action("save", 100))
        .action(action("search", 10))
        .action(action("export", 10));
    let measured = vec![
        CommandChromeMeasuredAction::new("save", 40),
        CommandChromeMeasuredAction::new("search", 40),
        CommandChromeMeasuredAction::new("export", 40),
    ];
    let cloned_measurements = vec![
        measured[0].clone(),
        measured[1].clone(),
        measured[2].clone(),
    ];
    assert_eq!(measured, cloned_measurements);
    let plan = toolbar.plan_overflow(90, 10, &cloned_measurements);

    assert_eq!(vec!["save", "search"], plan.visible_action_ids());
    assert_eq!(vec!["export"], plan.hidden_action_ids());
    assert!(plan.overflow_trigger_visible());
}

#[test]
fn accelerator_composes_existing_toolbar_event_without_host_command() {
    let mut toolbar = icon_toolbar().action(
        CommandChromeAction::new("bold", "Bold")
            .icon(icon())
            .tooltip("Bold")
            .accelerator(KeyCombo::command_or_control("b")),
    );

    assert_eq!(
        vec![
            CommandChromeToolbarEvent::AcceleratorTriggered {
                action_id: "bold".into(),
                combo: KeyCombo::command_or_control("b"),
            },
            CommandChromeToolbarEvent::CommandActivated {
                action_id: "bold".into(),
            },
        ],
        toolbar.apply_action(CommandChromeToolbarAction::TriggerAccelerator {
            input: katana_ui_core::molecule::toolbar::ToolbarKeyInput::new("b")
                .command_or_control(),
            focus: katana_ui_core::molecule::toolbar::ToolbarFocusState::new("surface"),
        })
    );
}

pub(super) fn icon_toolbar() -> CommandChromeToolbar {
    CommandChromeToolbar::new().display_mode(CommandChromeDisplayMode::IconOnly)
}

pub(super) fn action(id: &str, priority: i32) -> CommandChromeAction {
    CommandChromeAction::new(id, id)
        .icon(icon())
        .tooltip(id)
        .priority(ToolbarPriority::new(priority))
}

pub(super) fn icon() -> UiIconProps {
    UiIconProps::new("<svg viewBox=\"0 0 16 16\"><path d=\"M1 1h14v14H1z\"/></svg>")
}

pub(super) fn empty_icon() -> UiIconProps {
    UiIconProps::new("  ")
}
