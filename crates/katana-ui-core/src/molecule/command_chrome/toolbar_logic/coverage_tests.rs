use super::*;
use crate::interaction::placement::{Rect, Size};
use crate::molecule::command_chrome::{
    CommandChromeDropdown, CommandChromeDropdownItem, CommandChromeDropdownLayout,
    CommandChromeDropdownTrigger,
};
use crate::molecule::toolbar::{
    KeyCombo, ToolbarFocusState, ToolbarKeyInput, ToolbarKeyboardInput, ToolbarPriority,
};

#[test]
fn press_action_uses_the_same_non_dropdown_route_as_activate() {
    let mut toolbar = CommandChromeToolbar::new().action(CommandChromeAction::new("run", "Run"));
    assert_eq!(
        toolbar.apply_action(CommandChromeToolbarAction::Press {
            action_id: "run".into(),
        }),
        toolbar.apply_action(CommandChromeToolbarAction::Activate {
            action_id: "run".into(),
        })
    );
}

#[test]
fn validate_filters_icon_only_and_dropdown_violations() {
    let toolbar = CommandChromeToolbar::new()
        .display_mode(CommandChromeDisplayMode::IconOnly)
        .action(CommandChromeAction::new("no-icon", "No icon"))
        .action(
            CommandChromeAction::new("empty-dropdown", "Empty dropdown").dropdown(
                CommandChromeDropdown::new(CommandChromeDropdownTrigger::Primary),
            ),
        );
    let violations = toolbar.validate();
    assert_eq!(violations.len(), 5);
    assert!(violations.iter().any(|violation| matches!(
        violation,
        CommandChromeContractViolation::MissingIconOnlyIcon { action_id }
        if action_id.as_str() == "no-icon"
    )));
    assert!(violations.iter().any(|violation| matches!(
        violation,
        CommandChromeContractViolation::EmptyDropdownItems { action_id }
        if action_id.as_str() == "empty-dropdown"
    )));
}

#[test]
fn apply_action_covers_keyboard_paths_for_focus_and_trigger_actions() {
    let mut toolbar = CommandChromeToolbar::new().action(
        CommandChromeAction::new("format", "Format").accelerator(KeyCombo::command_or_control("f")),
    );
    assert_eq!(
        vec![CommandChromeToolbarEvent::FocusChanged {
            action_id: "format".into()
        }],
        toolbar.apply_action(CommandChromeToolbarAction::Keyboard {
            input: ToolbarKeyboardInput::Home,
        })
    );
    assert!(
        toolbar
            .apply_action(CommandChromeToolbarAction::Keyboard {
                input: ToolbarKeyboardInput::Enter,
            })
            .iter()
            .any(|event| matches!(
                event,
                CommandChromeToolbarEvent::CommandActivated { action_id }
                    if action_id.as_str() == "format"
            ))
    );

    let accelerator = toolbar.apply_action(CommandChromeToolbarAction::TriggerAccelerator {
        input: ToolbarKeyInput::new("f").command_or_control(),
        focus: ToolbarFocusState::new("editor"),
    });
    assert_eq!(2, accelerator.len());
    assert!(
        accelerator
            .iter()
            .any(|event| matches!(event, CommandChromeToolbarEvent::AcceleratorTriggered { action_id, .. } if action_id.as_str() == "format"))
    );
    assert!(
        accelerator
            .iter()
            .any(|event| matches!(event, CommandChromeToolbarEvent::CommandActivated { action_id } if action_id.as_str() == "format"))
    );
}

#[test]
fn plan_overflow_ignores_unknown_measured_actions() {
    let split = crate::molecule::toolbar::SplitAction::new(
        crate::molecule::toolbar::SplitActionPart::new(),
        crate::molecule::toolbar::SplitActionPart::new(),
    );
    let accelerator = KeyCombo::command_or_control("s");
    let split_action = CommandChromeAction::new("split", "Split")
        .accelerator(accelerator.clone())
        .group_id("editing")
        .split(split.clone())
        .tooltip("Split options")
        .accessibility_label("Split command");
    assert_eq!(Some(&split), split_action.split_model());
    assert_eq!(
        split_action.to_toolbar_action(),
        crate::molecule::toolbar::ToolbarAction::new("split", "Split")
            .accelerator(accelerator)
            .group_id("editing")
            .split(split)
            .tooltip("Split options")
            .accessibility_label("Split command")
    );

    let toolbar = CommandChromeToolbar::new()
        .action(CommandChromeAction::new("left", "Left"))
        .action(CommandChromeAction::new("right", "Right"));
    let measurements = vec![
        CommandChromeMeasuredAction::new(
            crate::molecule::toolbar::ToolbarActionId::new("left"),
            10,
        ),
        CommandChromeMeasuredAction::new("missing", 20),
    ];
    let cloned_left = measurements[0].clone();
    assert_eq!(measurements[0], cloned_left);
    let plan = toolbar.plan_overflow(64, 16, &measurements);
    let expected =
        ToolbarOverflowPlanner::plan(&crate::molecule::toolbar::ToolbarOverflowInput::new(
            64,
            16,
            toolbar.overflow_strategy,
            vec![MeasuredToolbarAction::new(
                "left",
                10,
                ToolbarPriority::default(),
            )],
        ));
    assert_eq!(plan, expected);
}

#[test]
fn apply_action_routes_dropdown_keyboard_when_dropdown_is_open() {
    let mut toolbar = CommandChromeToolbar::new()
        .action(
            CommandChromeAction::new("menu", "Menu").dropdown(
                CommandChromeDropdown::new(CommandChromeDropdownTrigger::Primary)
                    .item(CommandChromeDropdownItem::new("item", "Item"))
                    .item(CommandChromeDropdownItem::new("second", "Second")),
            ),
        )
        .action(CommandChromeAction::new("other", "Other"));
    toolbar.update_dropdown_layout(
        "menu".into(),
        CommandChromeDropdownLayout::new(
            Rect::new(0, 0, 10, 10),
            Rect::new(0, 0, 100, 100),
            Size::new(40, 20),
        ),
    );
    assert!(toolbar.open_primary_dropdown(&"menu".into()).is_some());
    let events = toolbar.apply_action(CommandChromeToolbarAction::Keyboard {
        input: ToolbarKeyboardInput::ArrowDown,
    });
    assert_eq!(1, events.len());
    assert!(matches!(
        events[0],
        CommandChromeToolbarEvent::DropdownFocusChanged { .. }
    ));
}
