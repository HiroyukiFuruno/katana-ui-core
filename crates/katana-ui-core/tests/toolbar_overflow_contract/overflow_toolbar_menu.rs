use super::*;

#[test]
fn overflow_hides_lowest_priority_and_trailing_ties_first() {
    let actions = vec![
        measured("save", 40, 100),
        measured("search", 40, 10),
        measured("export", 40, 10),
        measured("settings", 40, 50),
    ];
    let input = ToolbarOverflowInput::new(110, 10, ToolbarStrategy::Menu, actions);

    let first_plan = ToolbarOverflowPlanner::plan(&input);
    let second_plan = ToolbarOverflowPlanner::plan(&input);

    assert_eq!(first_plan, second_plan);
    assert_eq!(vec!["save", "settings"], first_plan.visible_action_ids());
    assert_eq!(vec!["export", "search"], first_plan.hidden_action_ids());
    assert!(first_plan.overflow_trigger_visible());
}

#[test]
fn overflow_handles_fit_non_menu_strategies_and_exhausted_actions() {
    let fitting = ToolbarOverflowPlanner::plan(&ToolbarOverflowInput::new(
        100,
        10,
        ToolbarStrategy::Menu,
        vec![measured("save", 40, 10)],
    ));
    assert_eq!(vec!["save"], fitting.visible_action_ids());
    assert!(fitting.hidden_action_ids().is_empty());
    assert!(!fitting.overflow_trigger_visible());

    for strategy in [ToolbarStrategy::Hide, ToolbarStrategy::Custom] {
        let plan = ToolbarOverflowPlanner::plan(&ToolbarOverflowInput::new(
            39,
            10,
            strategy,
            vec![measured("save", 40, 10)],
        ));
        assert!(plan.visible_action_ids().is_empty());
        assert_eq!(vec!["save"], plan.hidden_action_ids());
        assert!(!plan.overflow_trigger_visible());
    }

    let exhausted = ToolbarOverflowPlanner::plan(&ToolbarOverflowInput::new(
        0,
        10,
        ToolbarStrategy::Menu,
        vec![measured("save", 40, 10)],
    ));
    assert!(exhausted.visible_action_ids().is_empty());
    assert_eq!(vec!["save"], exhausted.hidden_action_ids());
    assert!(exhausted.overflow_trigger_visible());
}

#[test]
fn display_mode_change_invalidates_measured_widths_before_recompute() {
    let mut state = ToolbarState::new(ToolbarDisplayMode::IconLeading).with_measured_width(
        MeasuredToolbarAction::new("save", 72, ToolbarPriority::new(10)),
    );

    let invalidated = state.set_display_mode(ToolbarDisplayMode::IconOnly);

    assert!(invalidated);
    assert!(state.measured_widths().is_empty());
    assert_eq!(ToolbarDisplayMode::IconOnly, state.display_mode());
}

#[test]
fn toolbar_menu_placement_uses_shared_placement_engine() {
    let request = PlacementRequest::new(
        AnchorKind::virtual_rect(Rect::new(120, 190, 40, 24)),
        Placement::BottomStart,
        Size::new(120, 80),
        Rect::new(0, 0, 320, 220),
    )
    .clamp_margin(8);

    let result = ToolbarPlacementRequest::Menu.resolve(&request);

    assert_eq!(Placement::TopStart, result.placement_used);
}

#[test]
fn toolbar_options_expose_context_menu_hook_anchor() {
    let anchor = ContextMenuAnchor::VirtualRect(ContextMenuRect::new(12, 24, 80, 32));
    let options = ToolbarOptions::new().context_menu_anchor(anchor.clone());

    assert_eq!(Some(&anchor), options.context_menu_anchor_model());
}

#[test]
fn toolbar_options_preserve_density_overflow_groups_and_default_contract() {
    let group = ToolbarGroup::new("editing");
    let configured = ToolbarOptions::default()
        .density(ToolbarDensity::Spacious)
        .overflow_strategy(ToolbarStrategy::Custom)
        .group(group);

    assert_ne!(configured, ToolbarOptions::new());
    assert!(configured.validate().is_empty());
}

#[test]
fn toolbar_identifiers_accept_owned_values_and_expose_priority() {
    let action_id = katana_ui_core::molecule::toolbar::ToolbarActionId::from("save".to_string());
    let group_id = ToolbarGroupId::from("editing".to_string());
    let priority = ToolbarPriority::new(-4);

    assert_eq!("save", action_id.as_str());
    assert_eq!("editing", group_id.as_str());
    assert_eq!(-4, priority.value());
}

#[test]
fn group_boundaries_create_dividers_and_overflow_sections() {
    let edit_group = ToolbarGroupId::new("edit");
    let view_group = ToolbarGroupId::new("view");
    let build_group = ToolbarGroupId::new("build");
    let groups = vec![
        ToolbarGroup::new(edit_group.clone()).label("Edit"),
        ToolbarGroup::new(view_group.clone()).label("View"),
        ToolbarGroup::new(build_group.clone()).divider(false),
    ];
    let actions = vec![
        ToolbarAction::new("cut", "Cut").group_id(edit_group.clone()),
        ToolbarAction::new("copy", "Copy").group_id(edit_group),
        ToolbarAction::new("preview", "Preview").group_id(view_group),
        ToolbarAction::new("run", "Run").group_id(build_group),
    ];

    let dividers = ToolbarGroupLayout::visible_group_dividers(&actions, &groups);
    let sections = ToolbarOverflowPlanner::overflow_menu_sections(&actions[1..], &groups);

    assert_eq!(vec!["preview"], divider_targets(&dividers));
    assert_eq!(3, sections.len());
    assert_eq!(Some("Edit"), sections[0].label());
    assert_eq!(Some("View"), sections[1].label());
    assert_eq!(None, sections[2].label());
    assert!(!groups[2].divider_model());
}

pub(super) fn measured(id: &str, width: u32, priority: i32) -> MeasuredToolbarAction {
    MeasuredToolbarAction::new(id, width, ToolbarPriority::new(priority))
}

pub(super) fn divider_targets(
    dividers: &[katana_ui_core::molecule::toolbar::ToolbarGroupDivider],
) -> Vec<&str> {
    dividers
        .iter()
        .map(|divider| divider.before_action_id().as_str())
        .collect()
}
