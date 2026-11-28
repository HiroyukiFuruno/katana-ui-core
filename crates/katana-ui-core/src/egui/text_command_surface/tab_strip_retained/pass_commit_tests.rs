use super::*;

#[test]
fn committed_foreign_pass_survives_root_then_foreign_coverage_regression() {
    let context = egui::Context::default();
    let commit = TabStripPassCommit::committed();

    run_foreign(&context, |ui| commit.watch(ui.ctx()));
    assert!(commit.is_committed());
    run_root(&context, |_| {});
    run_foreign(&context, |_| {});

    assert!(commit.is_committed());
    assert!(!commit.is_discarded());
}

#[test]
fn discarded_same_viewport_pass_stays_discarded_coverage_regression() -> Result<(), &'static str> {
    let context = egui::Context::default();
    let max_passes = std::num::NonZeroUsize::new(2).ok_or("two passes")?;
    context.options_mut(|options| options.max_passes = max_passes);
    let commit = TabStripPassCommit::committed();

    run_root(&context, |ui| {
        commit.watch(ui.ctx());
        if ui.ctx().current_pass_index() == 0 {
            ui.ctx().request_discard("tab strip retry");
        }
    });

    assert!(commit.is_discarded());
    Ok(())
}

#[test]
fn late_discard_retries_same_viewport_coverage_regression() -> Result<(), &'static str> {
    let context = egui::Context::default();
    let max_passes = std::num::NonZeroUsize::new(2).ok_or("two passes")?;
    context.options_mut(|options| options.max_passes = max_passes);
    let commit = TabStripPassCommit::committed();
    let requested = Arc::new(std::sync::atomic::AtomicBool::new(false));

    run_root(&context, |ui| {
        commit.watch(ui.ctx());
        let requested = Arc::clone(&requested);
        ui.ctx().on_end_pass(
            "test late tab strip discard",
            Arc::new(move |ui| {
                if !requested.swap(true, std::sync::atomic::Ordering::AcqRel) {
                    ui.ctx().request_discard("late tab strip discard");
                }
            }),
        );
    });
    run_root(&context, |_| {});

    assert!(commit.is_discarded());
    Ok(())
}

fn run_foreign(context: &egui::Context, render: impl FnOnce(&mut egui::Ui)) {
    let viewport = foreign_viewport();
    let mut input = egui::RawInput {
        viewport_id: viewport,
        ..Default::default()
    };
    input.viewports.insert(
        viewport,
        egui::ViewportInfo {
            parent: Some(egui::ViewportId::ROOT),
            ..Default::default()
        },
    );
    run(context, input, render);
}

fn run_root(context: &egui::Context, render: impl FnOnce(&mut egui::Ui)) {
    let mut input = egui::RawInput::default();
    input.viewports.insert(
        foreign_viewport(),
        egui::ViewportInfo {
            parent: Some(egui::ViewportId::ROOT),
            ..Default::default()
        },
    );
    run(context, input, render);
}

fn run(context: &egui::Context, input: egui::RawInput, render: impl FnOnce(&mut egui::Ui)) {
    let mut render = Some(render);
    let mut output = context.run_ui(input, |ui| {
        if let Some(render) = render.take() {
            render(ui);
        }
    });
    output.textures_delta.clear();
}

fn foreign_viewport() -> egui::ViewportId {
    egui::ViewportId::from_hash_of("tab-strip-pass-commit-foreign")
}
