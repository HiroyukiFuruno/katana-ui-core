use super::*;

#[test]
fn toast_stack_renders_actions_and_exposes_option_contract() {
    let options = ToastStackOptions {
        position: ToastPosition::TopCenter,
        max_visible: 2,
        dedup_strategy: ToastDedupStrategy::ById,
        default_duration_ms: 7_000,
        pause_on_hover: false,
        stack_gap: 14,
        ..ToastStackOptions::default()
    };
    let mut manager = ToastStackManager::new().options(options);
    let _ = manager.apply_action(ToastStackAction::Enqueue(
        ToastPayload::new("sync", "同期しました")
            .action(ToastAction::new("open", "開く", ToastActionKind::Primary))
            .action(ToastAction::new(
                "ignore",
                "閉じる",
                ToastActionKind::Secondary,
            )),
    ));
    let contract = manager.visual_contract();
    let node = UiNode::from(manager);
    let toast = node.children().first();
    assert!(toast.is_some(), "visible toast is rendered");
    let Some(toast) = toast else {
        return;
    };

    assert_eq!(ToastPosition::TopCenter, contract.position);
    assert_eq!(2, contract.max_visible);
    assert_eq!(ToastDedupStrategy::ById, contract.dedup_strategy);
    assert_eq!(7_000, contract.default_duration_ms);
    assert!(!contract.pause_on_hover);
    assert_eq!(14, contract.stack_gap);
    assert!(toast.children().iter().any(|it| {
        it.kind() == UiNodeKind::Button
            && it.props().label == "開く"
            && it.props().variant == UiVariant::Filled
    }));
    assert!(toast.children().iter().any(|it| {
        it.kind() == UiNodeKind::Button
            && it.props().label == "閉じる"
            && it.props().variant == UiVariant::Text
    }));
}

#[test]
fn toast_zero_queue_capacity_reports_incoming_overflow_and_records_callbacks() {
    let options = ToastStackOptions {
        max_visible: 0,
        max_queued: 0,
        ..ToastStackOptions::default()
    };
    let mut manager = ToastStackManager::default().options(options);

    let events = manager.apply_action(ToastStackAction::Enqueue(ToastPayload::new(
        "blocked", "blocked",
    )));

    assert!(matches!(
        events.as_slice(),
        [
            ToastStackEvent::ToastQueueOverflow { dropped_id },
            ToastStackEvent::ToastQueued { id }
        ] if dropped_id == "blocked" && id == "blocked"
    ));
    assert_eq!(events, manager.callback_log());
}

#[test]
fn toast_actions_cover_empty_dismiss_persistent_tick_and_dismiss_all() {
    let options = ToastStackOptions {
        max_visible: 1,
        ..ToastStackOptions::default()
    };
    let mut manager = ToastStackManager::new().options(options);

    assert!(
        manager
            .apply_action(ToastStackAction::Dismiss("missing".to_string()))
            .is_empty()
    );
    let _ = manager.apply_action(ToastStackAction::Enqueue(
        ToastPayload::new("persistent", "persistent").duration_ms(0),
    ));
    let _ = manager.apply_action(ToastStackAction::Enqueue(ToastPayload::new(
        "queued", "queued",
    )));
    assert!(
        manager
            .apply_action(ToastStackAction::Tick(10_000))
            .is_empty()
    );
    assert_eq!(None, manager.state().visible[0].remaining_duration_ms);

    let dismissed = manager.apply_action(ToastStackAction::DismissAll);
    assert!(matches!(
        dismissed.as_slice(),
        [ToastStackEvent::ToastDismissed {
            id,
            reason: ToastDismissReason::DismissAll
        }] if id == "persistent"
    ));
    assert!(manager.state().visible.is_empty());
    assert!(manager.state().queued.is_empty());
}

#[test]
fn toast_focus_pause_resume_and_timeout_emit_complete_event_sequence() {
    let mut manager = ToastStackManager::new();
    let _ = manager.apply_action(ToastStackAction::Enqueue(
        ToastPayload::new("short", "short").duration_ms(10),
    ));

    assert_eq!(
        vec![ToastStackEvent::ToastPaused],
        manager.apply_action(ToastStackAction::FocusInside(true))
    );
    assert!(
        manager
            .apply_action(ToastStackAction::FocusInside(true))
            .is_empty()
    );
    assert!(manager.apply_action(ToastStackAction::Tick(10)).is_empty());
    assert_eq!(
        vec![ToastStackEvent::ToastResumed],
        manager.apply_action(ToastStackAction::Resume)
    );

    let timed_out = manager.apply_action(ToastStackAction::Tick(10));
    assert!(matches!(
        timed_out.as_slice(),
        [
            ToastStackEvent::ToastTimedOut { id: timed_out_id },
            ToastStackEvent::ToastDismissed {
                id: dismissed_id,
                reason: ToastDismissReason::Timeout
            }
        ] if timed_out_id == "short" && dismissed_id == "short"
    ));
}
