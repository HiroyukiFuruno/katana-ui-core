use katana_ui_core::render_model::{UiNode, UiNodeKind, UiTone, UiVariant};

use katana_ui_core::widget::molecules::{
    Banner, BannerAccessibilityRole, BannerAction, BannerActionKind, BannerCommand, BannerDensity,
    BannerEvent, BannerLiveRegion, BannerPlacementHint, BannerSeverity, ToastAction,
    ToastActionKind, ToastDedupStrategy, ToastDismissReason, ToastPayload, ToastPosition,
    ToastReplaceKind, ToastStackAction, ToastStackDirection, ToastStackEvent, ToastStackManager,
    ToastStackOptions,
};

#[test]
fn toast_dedup_replaces_queued_and_honors_severity_and_duration_policy() {
    let queued_options = ToastStackOptions {
        max_visible: 0,
        dedup_strategy: ToastDedupStrategy::ById,
        ..ToastStackOptions::default()
    };
    let mut queued_manager = ToastStackManager::new().options(queued_options);
    let _ = queued_manager.apply_action(ToastStackAction::Enqueue(ToastPayload::new(
        "queued", "before",
    )));
    let queued_replacement = queued_manager.apply_action(ToastStackAction::Enqueue(
        ToastPayload::new("queued", "after"),
    ));
    assert!(matches!(
        queued_replacement.as_slice(),
        [ToastStackEvent::ToastReplaced {
            id,
            kind: ToastReplaceKind::Queued
        }] if id == "queued"
    ));
    assert_eq!("after", queued_manager.state().queued[0].message);

    let severity_options = ToastStackOptions {
        dedup_strategy: ToastDedupStrategy::ByIdAndSeverity,
        replace_resets_duration: true,
        ..ToastStackOptions::default()
    };
    let mut severity_manager = ToastStackManager::new().options(severity_options);
    let _ = severity_manager.apply_action(ToastStackAction::Enqueue(
        ToastPayload::new("same", "neutral").duration_ms(100),
    ));
    let _ = severity_manager.apply_action(ToastStackAction::Tick(40));
    let different = severity_manager.apply_action(ToastStackAction::Enqueue(
        ToastPayload::new("same", "warning")
            .severity(UiTone::Warning)
            .duration_ms(200),
    ));
    assert!(matches!(
        different.as_slice(),
        [ToastStackEvent::ToastShown { id }] if id == "same"
    ));

    let reset = severity_manager.apply_action(ToastStackAction::Enqueue(
        ToastPayload::new("same", "warning replaced")
            .severity(UiTone::Warning)
            .duration_ms(300),
    ));
    assert!(matches!(
        reset.as_slice(),
        [ToastStackEvent::ToastReplaced {
            id,
            kind: ToastReplaceKind::Visible
        }] if id == "same"
    ));
    assert_eq!(
        Some(300),
        severity_manager.state().visible[1].remaining_duration_ms
    );
}

#[path = "banner_toast_stack_contract/toast_actions.rs"]
mod toast_actions;

#[path = "banner_toast_stack_contract/toast_action_visible.rs"]
mod toast_action_visible;

#[path = "banner_toast_stack_contract/banner_severity_contract.rs"]
mod banner_severity_contract;
