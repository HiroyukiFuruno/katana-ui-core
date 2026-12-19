use super::*;

#[test]
fn every_display_mode_maps_without_fallback_semantics() {
    assert_eq!(
        crate::molecule::toolbar::ToolbarDisplayMode::IconOnly,
        CommandChromeDisplayMode::IconOnly.into()
    );
    assert_eq!(
        crate::molecule::toolbar::ToolbarDisplayMode::IconLeading,
        CommandChromeDisplayMode::IconLeading.into()
    );
    assert_eq!(
        crate::molecule::toolbar::ToolbarDisplayMode::IconTrailing,
        CommandChromeDisplayMode::IconTrailing.into()
    );
    assert_eq!(
        crate::molecule::toolbar::ToolbarDisplayMode::LabelOnly,
        CommandChromeDisplayMode::LabelOnly.into()
    );
}

#[test]
fn maps_toolbar_actions_to_toolbar_interactions() {
    let action_id: ToolbarActionId = "format".into();
    let group_id: ToolbarGroupId = "group-1".into();

    assert_eq!(
        Some(ToolbarInteractionAction::press(action_id.clone())),
        to_toolbar_action(CommandChromeToolbarAction::Press {
            action_id: action_id.clone()
        })
    );
    assert_eq!(
        Some(ToolbarInteractionAction::activate(action_id.clone())),
        to_toolbar_action(CommandChromeToolbarAction::Activate {
            action_id: action_id.clone()
        })
    );
    assert_eq!(
        Some(ToolbarInteractionAction::OpenOverflow),
        to_toolbar_action(CommandChromeToolbarAction::OpenOverflow)
    );
    assert_eq!(
        Some(ToolbarInteractionAction::open_split_dropdown(
            action_id.clone()
        )),
        to_toolbar_action(CommandChromeToolbarAction::OpenSplitDropdown {
            action_id: action_id.clone()
        })
    );
    assert_eq!(
        Some(ToolbarInteractionAction::ToggleGroupCollapse {
            group_id: group_id.clone()
        }),
        to_toolbar_action(CommandChromeToolbarAction::ToggleGroupCollapse { group_id })
    );
    assert_non_interaction_toolbar_actions(action_id);
}

pub(super) fn assert_non_interaction_toolbar_actions(action_id: ToolbarActionId) {
    assert!(
        to_toolbar_action(CommandChromeToolbarAction::UpdateDropdownLayout {
            action_id: action_id.clone(),
            layout: super::super::super::dropdown_model::CommandChromeDropdownLayout::new(
                Rect::new(0, 0, 10, 10),
                Rect::new(0, 0, 20, 20),
                Size::new(10, 20),
            ),
        })
        .is_none()
    );
    assert!(
        to_toolbar_action(CommandChromeToolbarAction::DismissDropdown {
            reason: crate::molecule::command_chrome::CommandChromeDropdownCloseReason::Escape,
        })
        .is_none()
    );
    assert!(
        to_toolbar_action(CommandChromeToolbarAction::SelectDropdownItem {
            action_id,
            item_id: "item".into()
        })
        .is_none()
    );
    assert!(
        to_toolbar_action(CommandChromeToolbarAction::DropdownKeyboard {
            input: CommandChromeDropdownKey::Enter
        })
        .is_none()
    );
}

#[test]
fn maps_toolbar_violations() {
    let action_id: ToolbarActionId = "format".into();
    assert_eq!(
        Some(
            CommandChromeContractViolation::MissingIconOnlyAccessibleName {
                action_id: action_id.clone()
            }
        ),
        map_toolbar_violation(ToolbarContractViolation::MissingIconOnlyAccessibleName {
            action_id: action_id.clone()
        })
    );
}

#[test]
fn maps_toolbar_events_to_command_chrome_events() {
    let action_id: ToolbarActionId = "copy".into();
    let combo = KeyCombo::command_or_control("c");
    let group_id: ToolbarGroupId = "group-1".into();

    assert_eq!(
        Some(CommandChromeToolbarEvent::CommandActivated {
            action_id: action_id.clone()
        }),
        map_toolbar_event(&ToolbarEvent::Command {
            action_id: action_id.clone()
        })
    );
    assert_eq!(
        Some(CommandChromeToolbarEvent::OverflowOpened),
        map_toolbar_event(&ToolbarEvent::OverflowOpened)
    );
    assert_eq!(
        Some(CommandChromeToolbarEvent::SplitDropdownOpened {
            action_id: action_id.clone(),
            placement: ToolbarPlacementRequest::Menu,
        }),
        map_toolbar_event(&ToolbarEvent::SplitDropdownOpened {
            action_id: action_id.clone(),
            placement: ToolbarPlacementRequest::Menu,
        })
    );
    assert_eq!(
        Some(CommandChromeToolbarEvent::AcceleratorTriggered {
            action_id: action_id.clone(),
            combo: combo.clone(),
        }),
        map_toolbar_event(&ToolbarEvent::AcceleratorTriggered {
            action_id: action_id.clone(),
            combo
        })
    );
    assert_eq!(
        Some(CommandChromeToolbarEvent::GroupCollapseToggled {
            group_id: group_id.clone()
        }),
        map_toolbar_event(&ToolbarEvent::GroupCollapseToggled { group_id })
    );
    assert_dropdown_key_mapping();
}
