use super::*;

#[test]
fn mode_changes_emit_typed_events() {
    let mut panel = panel().mode(PanelMode::Expanded);
    let modes = [
        PanelMode::IconOnly,
        PanelMode::Collapsed,
        PanelMode::FloatingOverlay,
        PanelMode::Expanded,
    ];
    let mut previous = PanelMode::Expanded;

    for mode in modes {
        let events = panel.apply_action(CollapsiblePanelAction::SetMode(mode));
        assert_eq!(mode, panel.state().mode);
        assert_eq!(
            Some(&CollapsiblePanelEvent::ModeChanged {
                from: previous,
                to: mode
            }),
            events.first()
        );
        previous = mode;
    }
}

#[test]
fn resize_clamps_and_reports_persist_id() {
    let mut panel = panel();
    let max_events = panel.apply_action(CollapsiblePanelAction::Resize(WIDTH_TOO_WIDE));
    let min_events = panel.apply_action(CollapsiblePanelAction::Resize(WIDTH_TOO_NARROW));

    assert_eq!(WIDTH_MIN, panel.state().width.current);
    assert!(matches!(
        max_events.as_slice(),
        [CollapsiblePanelEvent::WidthChanged { width, persist_id }]
            if *width == WIDTH_MAX && persist_id.as_deref() == Some("workspace.sidebar.width")
    ));
    assert!(matches!(
        min_events.as_slice(),
        [CollapsiblePanelEvent::WidthChanged { width, .. }] if *width == WIDTH_MIN
    ));
}

#[test]
fn reset_width_returns_to_default() {
    let mut panel = panel();
    panel.apply_action(CollapsiblePanelAction::Resize(WIDTH_TOO_WIDE));
    let events = panel.apply_action(CollapsiblePanelAction::ResetWidth);

    assert_eq!(WIDTH_DEFAULT, panel.state().width.current);
    assert!(matches!(
        events.as_slice(),
        [CollapsiblePanelEvent::WidthChanged { width, .. }] if *width == WIDTH_DEFAULT
    ));
}

#[test]
fn unpinned_hover_temporarily_expands_and_restores_mode() {
    let mut panel = panel()
        .mode(PanelMode::IconOnly)
        .pinned(false)
        .expand_on_hover(true);

    panel.apply_action(CollapsiblePanelAction::HoverTrigger);
    assert_eq!(PanelMode::Expanded, panel.rendered_mode());
    assert!(panel.state().hover_open);

    panel.apply_action(CollapsiblePanelAction::LeaveTrigger);
    assert_eq!(PanelMode::IconOnly, panel.rendered_mode());
    assert!(!panel.state().hover_open);
}

#[test]
fn pinned_panel_ignores_hover_trigger() {
    let mut panel = panel().mode(PanelMode::IconOnly).expand_on_hover(true);

    let events = panel.apply_action(CollapsiblePanelAction::HoverTrigger);

    assert!(events.is_empty());
    assert_eq!(PanelMode::IconOnly, panel.rendered_mode());
    assert!(!panel.state().hover_open);
}

#[test]
fn panel_identity_side_noops_and_pin_transitions_are_explicit() {
    let mut fixed_panel = panel()
        .side(PanelSide::Trailing)
        .mode(PanelMode::Expanded)
        .resize_handle(false)
        .pinned(false);
    let state_id = fixed_panel.state_id().clone();
    let tree = UiTree::new(fixed_panel.clone());
    assert_eq!(state_id, tree.root().props().state_id);

    assert!(
        fixed_panel
            .apply_action(CollapsiblePanelAction::SetMode(PanelMode::Expanded))
            .is_empty()
    );
    assert!(
        fixed_panel
            .apply_action(CollapsiblePanelAction::Resize(WIDTH_CURRENT))
            .is_empty()
    );
    assert!(
        fixed_panel
            .apply_action(CollapsiblePanelAction::ResetWidth)
            .is_empty()
    );
    assert!(
        fixed_panel
            .apply_action(CollapsiblePanelAction::LeaveTrigger)
            .is_empty()
    );
    assert!(
        fixed_panel
            .apply_action(CollapsiblePanelAction::Unpin)
            .is_empty()
    );
    assert_eq!(
        vec![CollapsiblePanelEvent::PinChanged { pinned: true }],
        fixed_panel.apply_action(CollapsiblePanelAction::Pin)
    );

    let mut resizable = panel().resize_handle(true);
    assert!(
        resizable
            .apply_action(CollapsiblePanelAction::Resize(WIDTH_CURRENT))
            .is_empty()
    );
    assert!(
        fixed_panel
            .apply_action(CollapsiblePanelAction::Pin)
            .is_empty()
    );
}

pub(super) fn panel() -> CollapsiblePanel {
    CollapsiblePanel::new(
        "Sidebar",
        ResizableWidth::new(
            WIDTH_MIN,
            WIDTH_MAX,
            WIDTH_DEFAULT,
            WIDTH_CURRENT,
            Some("workspace.sidebar.width"),
        ),
    )
    .resize_handle(true)
}
