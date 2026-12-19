use super::*;
use crate::egui::text_command_surface::KucGlobalActionTarget;

fn event(label: &[u8]) -> KucGlobalActionEvent {
    KucGlobalActionEvent {
        target: KucGlobalActionTarget::from_opaque_bytes(label),
    }
}

#[test]
fn second_discard_never_replays_a_prior_confirmed_shortcut() {
    let context = egui::Context::default();
    let replay = GlobalDiscardReplay::new(&context, "discard-replay-test-root");
    let first = event(b"first");
    let mut first_passes = Vec::new();
    let mut pass = 0;
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        first_passes.push(replay.take_replay(ui.ctx()));
        replay.record_current_pass(
            ui.ctx(),
            if pass == 0 {
                vec![first.clone()]
            } else {
                Vec::new()
            },
        );
        if pass == 0 {
            ui.ctx().request_discard("first shortcut pass");
        }
        pass += 1;
    });
    output.textures_delta.clear();
    assert_eq!(first_passes, vec![Vec::new(), vec![first]]);

    let mut second_passes = Vec::new();
    let mut second_pass = 0;
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        second_passes.push(replay.take_replay(ui.ctx()));
        replay.record_current_pass(ui.ctx(), Vec::new());
        if second_pass == 0 {
            ui.ctx().request_discard("unrelated later pass");
        }
        second_pass += 1;
    });
    output.textures_delta.clear();
    assert_eq!(second_passes, vec![Vec::new(), Vec::new()]);
}

#[test]
fn late_end_pass_discard_replays_shortcut_once_on_retry() {
    let context = egui::Context::default();
    let replay = GlobalDiscardReplay::new(&context, "late-discard-replay-root");
    let shortcut = event(b"late");
    let late_discard = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    let mut observed = Vec::new();

    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        observed.push(replay.take_replay(ui.ctx()));
        replay.record_current_pass(ui.ctx(), vec![shortcut.clone()]);
        let late_discard = std::sync::Arc::clone(&late_discard);
        ui.ctx().on_end_pass(
            "test late global shortcut discard",
            std::sync::Arc::new(move |ui| {
                if late_discard.swap(false, std::sync::atomic::Ordering::AcqRel) {
                    ui.ctx().request_discard("late global shortcut discard");
                }
            }),
        );
    });
    output.textures_delta.clear();

    assert_eq!(observed, vec![Vec::new(), vec![shortcut]]);
}

#[test]
fn foreign_viewport_does_not_consume_root_discard_replay() {
    let context = egui::Context::default();
    let replay = GlobalDiscardReplay::new(&context, "foreign-viewport-replay-root");
    let event = event(b"root");
    replay.record_current_pass(&context, vec![event.clone()]);

    let mut output = context.run_ui(secondary_viewport_input(), |ui| {
        ui.ctx()
            .request_discard("foreign viewport must not consume root replay");
    });
    output.textures_delta.clear();
    assert!(replay.take_replay(&context).is_empty());

    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        ui.ctx()
            .request_discard("root viewport replays its own pass");
    });
    output.textures_delta.clear();
    assert_eq!(vec![event], replay.take_replay(&context));
}

fn secondary_viewport_input() -> egui::RawInput {
    let viewport = egui::ViewportId::from_hash_of("global-discard-replay-secondary");
    let mut input = egui::RawInput {
        viewport_id: viewport,
        ..egui::RawInput::default()
    };
    input
        .viewports
        .insert(viewport, egui::ViewportInfo::default());
    input
}
