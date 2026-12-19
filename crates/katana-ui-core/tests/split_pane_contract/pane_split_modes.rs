use super::*;

#[test]
fn split_pane_resize_modes_gate_pointer_keyboard_and_reset_actions() {
    let mut pointer_only = SplitPane::new().resize_mode(SplitPaneResizeMode::PointerOnly);
    let keyboard = pointer_only.apply_action(&UiAction::split_pane_keyboard_resize(
        pointer_only.state_id().clone(),
        60,
    ));
    let pointer = pointer_only.apply_action(&UiAction::split_pane_resized(
        pointer_only.state_id().clone(),
        60,
    ));

    assert!(!keyboard.handled);
    assert!(pointer.handled);
    assert_eq!("60", pointer.after.value);

    let mut keyboard_only = SplitPane::new().resize_mode(SplitPaneResizeMode::KeyboardOnly);
    let pointer = keyboard_only.apply_action(&UiAction::split_pane_resized(
        keyboard_only.state_id().clone(),
        65,
    ));
    let keyboard = keyboard_only.apply_action(&UiAction::split_pane_keyboard_resize(
        keyboard_only.state_id().clone(),
        65,
    ));

    assert!(!pointer.handled);
    assert!(keyboard.handled);
    assert_eq!("65", keyboard.after.value);

    let mut locked = SplitPane::new().resize_mode(SplitPaneResizeMode::Disabled);
    let reset = locked.apply_action(&UiAction::split_pane_reset(locked.state_id().clone()));
    assert!(!reset.handled);
}

#[test]
fn split_pane_typed_drag_sequence_emits_ordered_events() {
    let mut split = SplitPane::new().min_percent(20).max_percent(80);
    let target = split.state_id().clone();

    let events = split.apply_split_action_sequence([
        SplitPaneAction::StartResize,
        SplitPaneAction::SetRatio(96),
        SplitPaneAction::EndResize,
    ]);

    assert_eq!(
        &[
            SplitPaneEvent::ResizeStarted {
                target: target.clone()
            },
            SplitPaneEvent::RatioChanged {
                target: target.clone(),
                ratio_percent: 80,
                clamped: true,
                source: SplitPaneResizeSource::Pointer,
            },
            SplitPaneEvent::ResizeEnded { target },
        ],
        events.as_slice()
    );
    assert!(matches!(
        UiEvent::SplitPane(events[1].clone()),
        UiEvent::SplitPane(SplitPaneEvent::RatioChanged {
            ratio_percent: 80,
            clamped: true,
            ..
        })
    ));
}

#[test]
fn split_pane_public_contract_does_not_absorb_shell_or_sidebar_contracts() {
    let split_pane_sources = [
        include_str!("../../src/layout/split_pane.rs"),
        include_str!("../../src/layout/split_pane/render_mode_resize.rs"),
        include_str!("../../src/layout/split_pane/value_percent_ratio.rs"),
        include_str!("../../src/layout/split_pane_actions.rs"),
        include_str!("../../src/layout/split_pane_contract.rs"),
        include_str!("../../src/render_model/typed_split_pane.rs"),
    ]
    .join("\n");

    for forbidden in [
        "AppShell",
        "CollapsiblePanel",
        "CollapsibleSidebar",
        "sidebar",
        "collapse",
        "viewer-editor",
        "storage",
        "persist",
    ] {
        assert!(
            !split_pane_sources.contains(forbidden),
            "SplitPane contract must not absorb {forbidden}"
        );
    }
}

#[test]
fn split_pane_options_value_and_legacy_value_cover_all_render_modes() {
    let options = SplitPaneOptions {
        axis: SplitPaneAxis::Vertical,
        ratio_percent: 90,
        min_percent: 20,
        max_percent: 80,
        reset_percent: 5,
        handle_width_px: 3,
        resize_mode: SplitPaneResizeMode::PointerOnly,
        overflow: OverflowBehavior::Fit,
    };
    let split = SplitPane::new().options(options);
    let resolved = split.options_value();

    assert_eq!(SplitPaneAxis::Vertical, resolved.axis);
    assert_eq!(80, resolved.ratio_percent);
    assert_eq!(20, resolved.min_percent);
    assert_eq!(80, resolved.max_percent);
    assert_eq!(20, resolved.reset_percent);
    assert_eq!(3, resolved.handle_width_px);
    assert_eq!(SplitPaneResizeMode::PointerOnly, resolved.resize_mode);
    assert_eq!(OverflowBehavior::Fit, resolved.overflow);

    let rendered = UiTree::new(split);
    assert_eq!(
        UiSplitPaneResizeMode::PointerOnly,
        rendered.root().props().split_pane.resize_mode
    );
    assert_eq!(
        UiLayoutAxis::Vertical,
        rendered.root().props().common.layout_axis
    );

    let valid = SplitPane::new().min_percent(20).max_percent(80).value("75");
    assert_eq!(75, valid.ratio_percent_value());
    let invalid = valid.value("not-a-ratio");
    assert_eq!(75, invalid.ratio_percent_value());
    let invalid_node = UiTree::new(invalid);
    assert_eq!("not-a-ratio", invalid_node.root().props().interaction.value);

    let keyboard_only =
        UiTree::new(SplitPane::new().resize_mode(SplitPaneResizeMode::KeyboardOnly));
    let disabled = UiTree::new(SplitPane::new().resize_mode(SplitPaneResizeMode::Disabled));
    assert_eq!(
        UiSplitPaneResizeMode::KeyboardOnly,
        keyboard_only.root().props().split_pane.resize_mode
    );
    assert_eq!(
        UiSplitPaneResizeMode::Disabled,
        disabled.root().props().split_pane.resize_mode
    );
}
