use super::*;

#[test]
fn split_pane_typed_action_builders_preserve_payloads_and_lifecycle() {
    let target = katana_ui_core::render_model::UiStateId::new("split");

    assert!(matches!(
        UiAction::split_pane_set_ratio(target.clone(), 45),
        UiAction::SplitPaneSetRatio {
            target: actual,
            ratio_percent: 45,
        } if actual == target
    ));
    assert!(matches!(
        UiAction::split_pane_reset_ratio(target.clone()),
        UiAction::SplitPaneResetRatio { target: actual } if actual == target
    ));
    assert!(matches!(
        UiAction::split_pane_start_resize(target.clone()),
        UiAction::SplitPaneStartResize { target: actual } if actual == target
    ));
    assert!(matches!(
        UiAction::split_pane_end_resize(target.clone()),
        UiAction::SplitPaneEndResize { target: actual } if actual == target
    ));
    assert!(matches!(
        UiAction::scroll_into_view(
            target.clone(),
            katana_ui_core::render_model::UiRect::new(1, 2, 3, 4),
        ),
        UiAction::ScrollIntoView {
            target: actual,
            target_rect,
        } if actual == target
            && target_rect == katana_ui_core::render_model::UiRect::new(1, 2, 3, 4)
    ));
}

#[test]
fn split_pane_resize_modes_emit_typed_source_and_disabled_rejections() {
    let mut pointer_only = SplitPane::new().resize_mode(SplitPaneResizeMode::PointerOnly);
    let keyboard_rejected = pointer_only.apply_split_action(SplitPaneAction::ResizeBy {
        delta_percent: 5,
        source: SplitPaneResizeSource::Keyboard,
    });
    assert!(matches!(
        keyboard_rejected.as_slice(),
        [SplitPaneEvent::ResizeRejected {
            reason: katana_ui_core::layout::SplitPaneRejectionReason::SourceNotAllowed,
            ..
        }]
    ));
    assert!(matches!(
        pointer_only
            .apply_split_action(SplitPaneAction::StartResize)
            .as_slice(),
        [SplitPaneEvent::ResizeStarted { .. }]
    ));
    assert!(matches!(
        pointer_only
            .apply_split_action(SplitPaneAction::EndResize)
            .as_slice(),
        [SplitPaneEvent::ResizeEnded { .. }]
    ));

    let mut keyboard_only = SplitPane::new().resize_mode(SplitPaneResizeMode::KeyboardOnly);
    assert!(matches!(
        keyboard_only
            .apply_split_action(SplitPaneAction::StartResize)
            .as_slice(),
        [SplitPaneEvent::ResizeRejected {
            reason: katana_ui_core::layout::SplitPaneRejectionReason::SourceNotAllowed,
            ..
        }]
    ));
    assert!(matches!(
        keyboard_only
            .apply_split_action(SplitPaneAction::ResizeBy {
                delta_percent: -5,
                source: SplitPaneResizeSource::Keyboard,
            })
            .as_slice(),
        [SplitPaneEvent::RatioChanged {
            source: SplitPaneResizeSource::Keyboard,
            ..
        }]
    ));

    let mut disabled = SplitPane::new().resize_mode(SplitPaneResizeMode::Disabled);
    for action in [
        SplitPaneAction::StartResize,
        SplitPaneAction::ResetRatio,
        SplitPaneAction::SetRatio(80),
    ] {
        assert!(matches!(
            disabled.apply_split_action(action).as_slice(),
            [SplitPaneEvent::ResizeRejected {
                reason: katana_ui_core::layout::SplitPaneRejectionReason::ResizeDisabled,
                ..
            }]
        ));
    }
}

#[test]
fn split_pane_component_action_covers_typed_lifecycle_hover_and_rejections() {
    let mut split = SplitPane::new().resize_mode(SplitPaneResizeMode::PointerAndKeyboard);
    let target = split.state_id().clone();
    assert!(!split.apply_action(&UiAction::focus(target.clone())).handled);

    for action in [
        UiAction::split_pane_set_ratio(target.clone(), 40),
        UiAction::split_pane_resize_by(target.clone(), 5, SplitPaneResizeSource::Keyboard),
        UiAction::split_pane_reset_ratio(target.clone()),
        UiAction::split_pane_start_resize(target.clone()),
        UiAction::split_pane_end_resize(target.clone()),
        UiAction::hover(target.clone(), true),
    ] {
        assert!(split.apply_action(&action).handled, "{}", action.name());
    }

    let wrong_target =
        split.apply_action(&UiAction::split_pane_set_ratio(UiStateId::new("other"), 60));
    let invalid_ratio = split.apply_action(&UiAction::SetValue {
        target: target.clone(),
        value: "invalid".to_string(),
        source: UiActionSource::SplitPane,
        progress: None,
        color_drag: None,
    });
    assert!(!wrong_target.handled);
    assert!(!invalid_ratio.handled);

    let mut disabled = SplitPane::new().resize_mode(SplitPaneResizeMode::Disabled);
    let dragging = disabled.apply_action(&UiAction::dragging(disabled.state_id().clone(), true));
    assert!(!dragging.handled);
}

#[test]
fn split_pane_clamp_reset_and_drag_lifecycle_are_deterministic() {
    let mut split = SplitPane::new()
        .min_percent(30)
        .max_percent(70)
        .reset_percent(55);

    let clamped = split.apply_action(&UiAction::split_pane_resized(split.state_id().clone(), 95));
    let drag_start = split.apply_action(&UiAction::dragging(split.state_id().clone(), true));
    let drag_end = split.apply_action(&UiAction::dragging(split.state_id().clone(), false));
    let reset = split.apply_action(&UiAction::split_pane_reset(split.state_id().clone()));

    assert!(clamped.handled);
    assert_eq!("70", clamped.after.value);
    assert_eq!("clamped:95->70", clamped.after.dismiss_reason);
    assert!(drag_start.after.dragging);
    assert!(!drag_end.after.dragging);
    assert_eq!("55", reset.after.value);
}
