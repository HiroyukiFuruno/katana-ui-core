use super::*;

#[test]
fn a_pass_marked_for_discard_before_show_never_publishes_selection_state() {
    let context = egui::Context::default();
    let (mut root, _) = fixture("abc", 1);
    for _ in 0..3 {
        frame(&context, &mut root, None);
    }
    let mut first = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(640.0, 360.0),
            )),
            ..Default::default()
        },
        |ui| {
            if ui.ctx().current_pass_index() == 0 {
                ui.ctx().request_discard("discard before root input");
            }
            let shown = root.show(ui).expect("show");
            if first.is_none() {
                first = Some(shown.ui_selection_after_input().clone());
            }
        },
    );
    output.textures_delta.clear();
    let observation = first.expect("first pass observation");
    assert_eq!(
        observation.availability(),
        KucUiSelectionAvailability::Provisional
    );
    assert!(observation.snapshot().is_none());
}

#[test]
fn restore_rejects_a_snapshot_invalidated_by_a_late_discard() {
    use katana_ui_core::egui::text_command_surface::{
        KucUiSelectionObservation, KucUiSelectionSnapshot,
    };
    use std::sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    };

    let context = egui::Context::default();
    let (mut root, _) = fixture("abc", 1);
    for _ in 0..3 {
        frame(&context, &mut root, None);
    }
    let observation = Arc::new(Mutex::new(None::<KucUiSelectionObservation>));
    let saved = Arc::new(Mutex::new(None::<KucUiSelectionSnapshot>));
    let once = Arc::new(AtomicBool::new(true));
    let end_observation = Arc::clone(&observation);
    let end_saved = Arc::clone(&saved);
    context.on_end_pass(
        "zz late selection discard",
        Arc::new(move |ui| {
            if once.swap(false, Ordering::SeqCst) {
                *end_saved.lock().expect("saved lock") = end_observation
                    .lock()
                    .expect("observation lock")
                    .as_ref()
                    .expect("rendered observation")
                    .snapshot()
                    .cloned();
                ui.ctx().request_discard("late selection discard");
            }
        }),
    );
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(640.0, 360.0),
            )),
            ..Default::default()
        },
        |ui| {
            let shown = root.show(ui).expect("show");
            *observation.lock().expect("observation lock") =
                Some(shown.ui_selection_after_input().clone());
        },
    );
    output.textures_delta.clear();
    let snapshot = saved
        .lock()
        .expect("saved lock")
        .take()
        .expect("end-pass snapshot");
    assert_eq!(
        root.restore_ui_selection_once(&snapshot.restore_request()),
        Err(KucUiSelectionRestoreError::Unavailable(
            KucUiSelectionAvailability::Provisional
        ))
    );
}

pub(super) fn fixture(text: &str, caret: usize) -> (EguiTextCommandSurfaceHostRoot, Events) {
    let events = Rc::new(RefCell::new(Vec::new()));
    let lease = selection_lease(text, caret, 1, Rc::clone(&events));
    (
        EguiTextCommandSurfaceRootFactory::new()
            .retain_with_lease(lease)
            .expect("root"),
        events,
    )
}

pub(super) fn selection_lease(
    text: &str,
    caret: usize,
    revision: u64,
    events: Events,
) -> EguiTextCommandSurfaceHostProjectionLease {
    let surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("snapshot-contract").value(text),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 640, 360),
    ));
    let mut presentation = TextSurfacePresentation::from_props(surface.props());
    presentation.selection_start = caret;
    presentation.selection_end = caret;
    presentation.focus_request = Some(TextSurfaceFocusRequest::new(
        TextSurfaceFocusRequestToken::new("initial-focus"),
        true,
    ));
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"snapshot-root",
        EguiTextCommandSurfacePresentation {
            text_state_id: None,
            text: presentation,
            toolbar: None,
            floating: None,
            search: None,
            context_menu: None,
        },
        TextCommandSurfaceStyle::standard().expect("style"),
    )
    .expect("token");
    EguiTextCommandSurfaceHostProjectionLease::new(
        token,
        move |context: KucRootEventBatchContext| {
            events
                .borrow_mut()
                .extend(context.text_events().iter().cloned());
            Ok(None)
        },
    )
}
