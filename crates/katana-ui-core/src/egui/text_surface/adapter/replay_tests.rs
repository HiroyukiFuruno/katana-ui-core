use crate::egui::text_surface::EguiTextSurfaceAdapter;
use crate::text_surface::TextSurfaceEvent;

fn surface_id() -> egui::Id {
    egui::Id::unique("replay-test-surface")
}

#[test]
fn discarded_pass_replays_only_its_current_events_once() {
    let context = egui::Context::default();
    let adapter = EguiTextSurfaceAdapter::default();
    let event = TextSurfaceEvent::FocusChanged(true);
    let mut observed = Vec::new();
    let mut pass = 0;

    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        observed.push(adapter.take_discard_replay_events(ui.ctx(), surface_id()));
        adapter.record_current_pass_events(ui.ctx(), surface_id(), vec![event.clone()]);
        if pass == 0 {
            ui.ctx()
                .request_discard("replay the current text-input pass");
        }
        pass += 1;
    });
    output.textures_delta.clear();

    assert_eq!(2, pass);
    assert_eq!(vec![Vec::new(), vec![event.clone()]], observed);

    let mut next_pass = Vec::new();
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        next_pass = adapter.take_discard_replay_events(ui.ctx(), surface_id());
        adapter.record_current_pass_events(ui.ctx(), surface_id(), Vec::new());
    });
    output.textures_delta.clear();
    assert!(next_pass.is_empty());
}

#[test]
fn late_end_pass_discard_replays_text_event_once_on_retry() {
    let context = egui::Context::default();
    let adapter = EguiTextSurfaceAdapter::default();
    let event = TextSurfaceEvent::FocusChanged(true);
    let late_discard = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    let mut observed = Vec::new();

    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        observed.push(adapter.take_discard_replay_events(ui.ctx(), surface_id()));
        adapter.record_current_pass_events(ui.ctx(), surface_id(), vec![event.clone()]);
        let late_discard = std::sync::Arc::clone(&late_discard);
        ui.ctx().on_end_pass(
            "test late text replay discard",
            std::sync::Arc::new(move |ui| {
                if late_discard.swap(false, std::sync::atomic::Ordering::AcqRel) {
                    ui.ctx().request_discard("late text replay discard");
                }
            }),
        );
    });
    output.textures_delta.clear();

    assert_eq!(observed, vec![Vec::new(), vec![event]]);
}

#[test]
fn foreign_viewport_does_not_consume_root_discard_replay() {
    let context = egui::Context::default();
    let adapter = EguiTextSurfaceAdapter::default();
    let event = TextSurfaceEvent::FocusChanged(true);
    adapter.record_current_pass_events(&context, surface_id(), vec![event.clone()]);

    let mut output = context.run_ui(secondary_viewport_input(), |ui| {
        ui.ctx()
            .request_discard("foreign viewport must not consume root replay");
    });
    output.textures_delta.clear();
    assert!(
        adapter
            .take_discard_replay_events(&context, surface_id())
            .is_empty()
    );

    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        ui.ctx()
            .request_discard("root viewport replays its own pass");
    });
    output.textures_delta.clear();
    assert_eq!(
        vec![event],
        adapter.take_discard_replay_events(&context, surface_id())
    );
}

fn secondary_viewport_input() -> egui::RawInput {
    let viewport = egui::ViewportId::from_hash_of("text-surface-replay-secondary");
    let mut input = egui::RawInput {
        viewport_id: viewport,
        ..egui::RawInput::default()
    };
    input
        .viewports
        .insert(viewport, egui::ViewportInfo::default());
    input
}
