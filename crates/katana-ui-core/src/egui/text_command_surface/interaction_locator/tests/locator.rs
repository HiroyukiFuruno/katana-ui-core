use super::super::targets::{
    TEXT_SURFACE_CONTEXT_TARGET_ID, append_generic_targets, append_text_surface_context_target,
};

use super::super::{
    AccessKitEvidence, AccessKitTargetClass, KucInteractionActionClass, KucInteractionLocatorError,
    KucInteractionRequestError, KucInteractionSelector, KucOpaqueInteractionRequest,
};

use super::common::{
    KUC_FRAME_STEP_ONE, KUC_LOCATOR_OWNER_FRAME, KUC_LOCATOR_REQUEST_REVISION,
    KUC_LOCATOR_STALE_FRAME, REQUEST_EVENT_COUNT_THREE, TEST_BOUNDS_SIZE_PX, ZERO_I32,
    evidence_for_toolbar_match, locator, target,
};

#[test]
fn same_bounds_match_their_own_identity_and_class_evidence() {
    let shared_bounds = crate::render_model::UiRect::new(
        ZERO_I32,
        ZERO_I32,
        TEST_BOUNDS_SIZE_PX,
        TEST_BOUNDS_SIZE_PX,
    );
    let evidence = vec![
        AccessKitEvidence {
            response_id: egui::Id::unique(("test", "first")),
            bounds: shared_bounds,
            label: "first".to_owned(),
            disabled: false,
            target_identity: "first".to_owned(),
            target_class: AccessKitTargetClass::Toolbar,
        },
        AccessKitEvidence {
            response_id: egui::Id::unique(("test", "second")),
            bounds: shared_bounds,
            label: "second".to_owned(),
            disabled: false,
            target_identity: "second".to_owned(),
            target_class: AccessKitTargetClass::Toolbar,
        },
    ];
    assert_eq!(
        evidence_for_toolbar_match(&evidence, "first").label,
        "first"
    );
    assert_eq!(
        evidence_for_toolbar_match(&evidence, "second").label,
        "second"
    );
}

#[test]
fn mismatched_bound_evidence_is_ignored_after_an_actual_surface_frame() {
    use crate::atom::TextArea;
    use crate::egui::text_command_surface::{
        EguiTextCommandSurface, EguiTextCommandSurfaceAdapter, TextCommandSurfaceStyle,
    };
    use crate::molecule::command_chrome::{CommandChromeAction, CommandChromeToolbar};
    use crate::text_surface::{TextSurface, TextSurfaceProps, TextSurfaceViewport};

    let text = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("locator-evidence").value("locator evidence"),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 320, 180),
    ));
    let mut surface =
        EguiTextCommandSurface::new(text).with_toolbar(CommandChromeToolbar::new().action(
            CommandChromeAction::new("mismatch-action", "Mismatch action"),
        ));
    let mut adapter = EguiTextCommandSurfaceAdapter::with_text_raster_config(
        crate::text_raster::PlatformTextRasterConfig::default(),
    )
    .expect("adapter");
    let style = TextCommandSurfaceStyle::standard().expect("style");
    let context = egui::Context::default();
    let mut output = None;
    crate::egui::run_ui_discard(
        &context,
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(320.0, 180.0),
            )),
            ..egui::RawInput::default()
        },
        |ui| {
            output = Some(adapter.show_with_tab_strip(
                ui,
                &mut surface,
                &style,
                None,
                None,
                None,
                None,
                None,
            ));
        },
    );
    let mut output = output
        .expect("actual frame ran")
        .expect("actual frame output");
    let actual_evidence = output.accesskit_evidence.clone();
    assert!(actual_evidence.iter().any(|entry| {
        entry.target_identity == "mismatch-action"
            && entry.target_class == AccessKitTargetClass::Toolbar
    }));
    let batch = super::super::super::root_event::build_event_batch(&mut output, None, Vec::new())
        .expect("root event batch");
    let event_context = batch.current_context();
    let mismatched = crate::egui::text_command_surface::accesskit_evidence::bind_frame(
        actual_evidence,
        "other-root",
        &event_context,
    );

    let locator = super::super::KucInteractionLocator::from_output(
        "root",
        &event_context,
        KUC_FRAME_STEP_ONE,
        &output,
        &mismatched,
    );

    assert!(matches!(
        locator.request(KucInteractionSelector::new(
            "mismatch-action",
            KucInteractionActionClass::Toolbar,
        )),
        Err(KucInteractionLocatorError::Missing)
    ));
}

#[path = "locator/ambiguous_duplicate_context.rs"]
mod ambiguous_duplicate_context;

#[path = "locator/closed_fails_target.rs"]
mod closed_fails_target;

#[path = "locator/input_once_raw.rs"]
mod input_once_raw;

#[path = "locator/action_targets_toolbar.rs"]
mod action_targets_toolbar;
