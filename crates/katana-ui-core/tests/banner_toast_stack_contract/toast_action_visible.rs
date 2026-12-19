use super::*;

#[test]
fn banner_action_disabled_state_suppresses_event() {
    let mut banner = Banner::new("adapter が未接続です")
        .action(BannerAction::new(
            "connect",
            "接続",
            BannerActionKind::Primary,
        ))
        .action(BannerAction::new("later", "後で", BannerActionKind::Secondary).disabled(true));

    let primary = banner.apply_action(BannerCommand::PressAction("connect".to_string()));
    assert!(matches!(
        primary.as_slice(),
        [BannerEvent::BannerActioned {
            action_id,
            kind: BannerActionKind::Primary,
            ..
        }] if action_id == "connect"
    ));
    let disabled = banner.apply_action(BannerCommand::PressAction("later".to_string()));
    assert!(disabled.is_empty());
}

#[test]
fn toast_enqueue_queues_beyond_max_visible_and_promotes_on_dismiss() {
    let options = ToastStackOptions {
        position: ToastPosition::BottomEnd,
        max_visible: 1,
        stack_gap: 12,
        ..ToastStackOptions::default()
    };
    let mut manager = ToastStackManager::new().options(options);
    let contract = manager.visual_contract();

    let first = manager.apply_action(ToastStackAction::Enqueue(ToastPayload::new("one", "one")));
    let second = manager.apply_action(ToastStackAction::Enqueue(ToastPayload::new("two", "two")));
    assert_eq!(ToastStackDirection::Up, contract.stack_direction);
    assert_eq!(12, contract.stack_gap);
    assert!(matches!(
        first.as_slice(),
        [ToastStackEvent::ToastShown { id }] if id == "one"
    ));
    assert!(matches!(
        second.as_slice(),
        [ToastStackEvent::ToastQueued { id }] if id == "two"
    ));
    assert_eq!(1, manager.state().visible.len());
    assert_eq!(1, manager.state().queued.len());

    let dismissed = manager.apply_action(ToastStackAction::Dismiss("one".to_string()));
    assert!(dismissed.iter().any(|it| matches!(
        it,
        ToastStackEvent::ToastShown { id } if id == "two"
    )));
}

#[test]
fn toast_dedup_by_id_replaces_visible_and_preserves_remaining_duration() {
    let options = ToastStackOptions {
        dedup_strategy: ToastDedupStrategy::ById,
        replace_resets_duration: false,
        ..ToastStackOptions::default()
    };
    let mut manager = ToastStackManager::new().options(options);

    let _ = manager.apply_action(ToastStackAction::Enqueue(
        ToastPayload::new("same", "before").duration_ms(100),
    ));
    let _ = manager.apply_action(ToastStackAction::Tick(40));
    let replaced = manager.apply_action(ToastStackAction::Enqueue(
        ToastPayload::new("same", "after").duration_ms(100),
    ));

    assert!(matches!(
        replaced.as_slice(),
        [ToastStackEvent::ToastReplaced {
            id,
            kind: ToastReplaceKind::Visible
        }] if id == "same"
    ));
    assert!(
        manager
            .state()
            .visible
            .iter()
            .any(|it| it.remaining_duration_ms == Some(60))
    );
}

#[test]
fn toast_pause_hover_and_focus_stop_duration_tick() {
    let mut manager = ToastStackManager::new();
    let _ = manager.apply_action(ToastStackAction::Enqueue(
        ToastPayload::new("slow", "wait").duration_ms(100),
    ));

    let pause = manager.apply_action(ToastStackAction::PauseHover(true));
    let _ = manager.apply_action(ToastStackAction::Tick(100));

    assert_eq!(vec![ToastStackEvent::ToastPaused], pause);
    assert_eq!(1, manager.state().visible.len());

    let resume = manager.apply_action(ToastStackAction::PauseHover(false));
    assert_eq!(vec![ToastStackEvent::ToastResumed], resume);
}

#[test]
fn toast_action_button_dismisses_with_typed_reason() {
    let mut manager = ToastStackManager::new();
    let payload = ToastPayload::new("saved", "保存しました").action(ToastAction::new(
        "undo",
        "元に戻す",
        ToastActionKind::Primary,
    ));
    let _ = manager.apply_action(ToastStackAction::Enqueue(payload));

    let events = manager.apply_action(ToastStackAction::ActivateToastAction {
        toast_id: "saved".to_string(),
        action_id: "undo".to_string(),
    });

    assert!(events.iter().any(|it| matches!(
        it,
        ToastStackEvent::ToastDismissed {
            id,
            reason: ToastDismissReason::Action(action_id)
        } if id == "saved" && action_id == "undo"
    )));
}

#[test]
fn toast_queue_overflow_drops_oldest() {
    let options = ToastStackOptions {
        max_visible: 0,
        max_queued: 1,
        ..ToastStackOptions::default()
    };
    let mut manager = ToastStackManager::new().options(options);
    let _ = manager.apply_action(ToastStackAction::Enqueue(ToastPayload::new("old", "old")));

    let events = manager.apply_action(ToastStackAction::Enqueue(ToastPayload::new("new", "new")));

    assert!(events.iter().any(|it| matches!(
        it,
        ToastStackEvent::ToastQueueOverflow { dropped_id } if dropped_id == "old"
    )));
    assert!(manager.state().queued.iter().any(|it| it.id == "new"));
}
