use super::*;

impl KucRootEventBatchForwarder for RecordingForwarder {
    type Error = ();

    fn forward_root_event_batch(
        &mut self,
        transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), Self::Error> {
        self.calls += 1;
        self.transport = Some(transport);
        Ok(())
    }
}

pub(super) fn style() -> TextCommandSurfaceStyle {
    TextCommandSurfaceStyle {
        text_raster: fixtures::text_raster(),
        text_paint: fixtures::text_paint(),
        chrome_raster: fixtures::raster_style(),
        chrome_paint: fixtures::paint_style(),
        search: fixtures::search_style(),
    }
}

pub(super) fn render(root: &mut EguiTextCommandSurfaceRoot) -> EguiTextCommandSurfaceRootOutput {
    use_all_fixture_contracts();
    let context = egui::Context::default();
    let mut result = None;
    let mut full = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(fixtures::FRAME_WIDTH, fixtures::FRAME_HEIGHT),
            )),
            ..egui::RawInput::default()
        },
        |ui| result = Some(root.show(ui, &style())),
    );
    full.textures_delta.clear();
    result
        .expect("root did not run")
        .expect("root frame failed")
}

pub(super) fn render_actual(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceRoot,
    events: Vec<egui::Event>,
) -> (egui::FullOutput, EguiTextCommandSurfaceRootOutput) {
    let mut result = None;
    let mut full = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(fixtures::FRAME_WIDTH, fixtures::FRAME_HEIGHT),
            )),
            events,
            ..egui::RawInput::default()
        },
        |ui| result = Some(root.show(ui, &style())),
    );
    full.textures_delta.clear();
    (
        full,
        result
            .expect("root did not run")
            .expect("root frame failed"),
    )
}

pub(super) fn render_actual_in_central_panel(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceRoot,
    events: Vec<egui::Event>,
) -> (egui::FullOutput, EguiTextCommandSurfaceRootOutput) {
    let mut result = None;
    let mut full = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(fixtures::FRAME_WIDTH, fixtures::FRAME_HEIGHT),
            )),
            events,
            ..egui::RawInput::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                result = Some(root.show(ui, &style()));
            });
        },
    );
    full.textures_delta.clear();
    (
        full,
        result
            .expect("root did not run")
            .expect("root frame failed"),
    )
}

pub(super) fn raw_input_snapshot(input: &egui::RawInput) -> String {
    format!("{input:#?}")
}

#[test]
fn same_raw_input_trace_produces_deterministic_closed_root_contracts() -> Result<(), String> {
    let first = render(&mut root());
    let second = render(&mut root());
    let mut first_forwarder = RecordingForwarder {
        calls: 0,
        transport: None,
    };
    let mut second_forwarder = RecordingForwarder {
        calls: 0,
        transport: None,
    };
    let first_receipt = first
        .events()
        .forward_once(&mut first_forwarder)
        .map_err(|_| "first root event forwarding failed".to_owned())?;
    let second_receipt = second
        .events()
        .forward_once(&mut second_forwarder)
        .map_err(|_| "second root event forwarding failed".to_owned())?;

    assert_eq!(first.frame().identity(), second.frame().identity());
    assert_eq!(
        first.frame().state_revision(),
        second.frame().state_revision()
    );
    assert_eq!(first.frame().dimensions(), second.frame().dimensions());
    assert_eq!(first.frame().rgba_hash(), second.frame().rgba_hash());
    assert_eq!(
        first.frame().paint_plan_hash(),
        second.frame().paint_plan_hash()
    );
    assert_eq!(first.frame().record_hash(), second.frame().record_hash());
    assert_eq!(
        first.frame().accessibility().snapshot_hash(),
        second.frame().accessibility().snapshot_hash()
    );
    assert_eq!(
        first_receipt.correlation_fingerprint(),
        second_receipt.correlation_fingerprint()
    );
    assert_eq!(
        first_receipt.event_batch_fingerprint(),
        second_receipt.event_batch_fingerprint()
    );
    assert_eq!(
        first_receipt.event_cardinality(),
        second_receipt.event_cardinality()
    );
    Ok(())
}
