use super::*;

#[test]
fn icon_only_requires_accessibility_label_or_tooltip() {
    let invalid = ToolbarOptions::new()
        .display_mode(ToolbarDisplayMode::IconOnly)
        .action(ToolbarAction::new("run", "Run"));
    let valid = ToolbarOptions::new()
        .display_mode(ToolbarDisplayMode::IconOnly)
        .action(ToolbarAction::new("save", "Save").tooltip("Save file"));

    assert_eq!(
        vec![ToolbarContractViolation::MissingIconOnlyAccessibleName {
            action_id: "run".into()
        }],
        invalid.validate()
    );
    assert!(valid.validate().is_empty());
}

#[test]
fn split_action_keeps_primary_and_secondary_disabled_state_independent() {
    let action = ToolbarAction::new("save-as", "Save As").split(SplitAction::new(
        SplitActionPart::new().disabled(true),
        SplitActionPart::new()
            .disabled(false)
            .tooltip("More save options"),
    ));
    let mut state = ToolbarState::new(ToolbarDisplayMode::IconLeading);

    let events = state.apply_action(
        &ToolbarInteractionAction::open_split_dropdown("save-as"),
        std::slice::from_ref(&action),
    );

    assert!(action.split_state().primary_disabled());
    assert!(!action.split_state().secondary_disabled());
    assert_eq!(Some(&"save-as".into()), state.split_open());
    assert_eq!(
        vec![ToolbarEvent::SplitDropdownOpened {
            action_id: "save-as".into(),
            placement: ToolbarPlacementRequest::Menu,
        }],
        events
    );
}

#[test]
fn toolbar_state_covers_noop_disabled_overflow_group_and_action_builder_paths() {
    let enabled = ToolbarAction::new("save", "Save");
    let primary_disabled = ToolbarAction::new("delete", "Delete").split(SplitAction::new(
        SplitActionPart::new().disabled(true),
        SplitActionPart::new(),
    ));
    let secondary_disabled = ToolbarAction::new("export", "Export").split(SplitAction::new(
        SplitActionPart::new(),
        SplitActionPart::new().disabled(true),
    ));
    let actions = vec![enabled, primary_disabled, secondary_disabled];
    let mut state = ToolbarState::new(ToolbarDisplayMode::IconLeading);

    assert!(!state.set_display_mode(ToolbarDisplayMode::IconLeading));
    assert!(
        state
            .apply_action(&ToolbarInteractionAction::press("missing"), &actions)
            .is_empty()
    );
    assert!(
        state
            .apply_action(&ToolbarInteractionAction::press("delete"), &actions)
            .is_empty()
    );
    assert_eq!(
        vec![ToolbarEvent::Command {
            action_id: "save".into()
        }],
        state.apply_action(&ToolbarInteractionAction::activate("save"), &actions)
    );
    assert_eq!(
        vec![ToolbarEvent::OverflowOpened],
        state.apply_action(&ToolbarInteractionAction::OpenOverflow, &actions)
    );
    assert_eq!(
        vec![ToolbarEvent::GroupCollapseToggled {
            group_id: "editing".into()
        }],
        state.apply_action(
            &ToolbarInteractionAction::toggle_group_collapse("editing"),
            &actions
        )
    );
    assert!(
        state
            .apply_action(
                &ToolbarInteractionAction::open_split_dropdown("missing"),
                &actions
            )
            .is_empty()
    );
    assert!(
        state
            .apply_action(
                &ToolbarInteractionAction::open_split_dropdown("export"),
                &actions
            )
            .is_empty()
    );
}

#[test]
fn toolbar_action_split_accelerator_and_grouped_sections_cover_public_boundaries() {
    let split = SplitAction::new(
        SplitActionPart::default().accessibility_label("Run"),
        SplitActionPart::default()
            .tooltip("More")
            .accessibility_label("More run actions"),
    );
    let action = ToolbarAction::new("run", "Run")
        .priority(ToolbarPriority::new(42))
        .split(split)
        .accessibility_label("Run command");
    assert!(action.has_accessible_name());
    assert!(!action.split_state().primary_disabled());
    assert!(!action.split_state().secondary_disabled());

    let combo = KeyCombo::command_or_control("K");
    assert!(combo.matches_input(&ToolbarKeyInput::new("k").with_modifier(KeyModifier::Command)));
    assert!(combo.matches_input(&ToolbarKeyInput::new("K").with_modifier(KeyModifier::Control)));
    assert!(!combo.matches_input(&ToolbarKeyInput::new("k").with_modifier(KeyModifier::Shift)));
    assert!(KeyCombo::new("F1", Vec::new()).matches_input(&ToolbarKeyInput::new("f1")));
    assert!(
        KeyCombo::new("K", vec![KeyModifier::Shift])
            .matches_input(&ToolbarKeyInput::new("k").with_modifier(KeyModifier::Shift))
    );

    let group = ToolbarGroupId::new("edit");
    let actions = vec![
        ToolbarAction::new("cut", "Cut").group_id(group.clone()),
        ToolbarAction::new("copy", "Copy").group_id(group.clone()),
        ToolbarAction::new("paste", "Paste").group_id(group),
    ];
    let sections = ToolbarOverflowPlanner::overflow_menu_sections(
        &actions,
        &[ToolbarGroup::new("edit").label("Edit")],
    );
    assert_eq!(1, sections.len());
    assert_eq!(Some("Edit"), sections[0].label());
}
