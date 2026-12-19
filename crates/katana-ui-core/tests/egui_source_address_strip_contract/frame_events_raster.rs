use super::*;

pub(super) fn strip() -> SourceAddressStrip {
    let mut strip = SourceAddressStrip::new(SourceAddressPresentation::new(
        "ソースアドレス",
        "ソースアドレスを入力",
        "ソースアドレス入力",
    ));
    strip.set_history(vec![SourceAddressEntry::new(
        SourceAddressPresentation::new("履歴項目", "履歴の説明", "履歴項目"),
        b"opaque-history-target",
    )]);
    strip.set_candidates(vec![SourceAddressEntry::new(
        SourceAddressPresentation::new("候補項目", "候補の説明", "候補項目"),
        b"opaque-candidate-target",
    )]);
    strip
}

pub(super) fn frame(
    context: &egui::Context,
    adapter: &mut EguiSourceAddressStripAdapter,
    strip: &mut SourceAddressStrip,
) -> Result<(egui::FullOutput, EguiSourceAddressStripOutput), String> {
    frame_with_events(context, adapter, strip, Vec::new())
}

pub(super) fn frame_with_events(
    context: &egui::Context,
    adapter: &mut EguiSourceAddressStripAdapter,
    strip: &mut SourceAddressStrip,
    events: Vec<egui::Event>,
) -> Result<(egui::FullOutput, EguiSourceAddressStripOutput), String> {
    let mut receipt = None;
    let mut output = context.run_ui(
        egui::RawInput {
            events,
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 120.0),
            )),
            ..egui::RawInput::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                receipt = Some(adapter.show(ui, strip));
            });
        },
    );
    output.textures_delta.clear();
    let receipt = receipt
        .ok_or_else(|| "source-address receipt was not produced".to_owned())?
        .map_err(|error| error.to_string())?;
    Ok((output, receipt))
}

pub(super) fn direct_frame_with_events(
    context: &egui::Context,
    adapter: &mut EguiSourceAddressStripAdapter,
    strip: &mut SourceAddressStrip,
    events: Vec<egui::Event>,
) -> Result<(egui::FullOutput, EguiSourceAddressStripOutput), String> {
    let mut receipt = None;
    let mut output = context.run_ui(
        egui::RawInput {
            events,
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 120.0),
            )),
            ..egui::RawInput::default()
        },
        |ui| receipt = Some(adapter.show(ui, strip)),
    );
    output.textures_delta.clear();
    let receipt = receipt
        .ok_or_else(|| "source-address direct receipt was not produced".to_owned())?
        .map_err(|error| error.to_string())?;
    Ok((output, receipt))
}

pub(super) fn assert_label_raster_failure(mut strip: SourceAddressStrip) -> Result<(), String> {
    let context = egui::Context::default();
    let mut adapter = EguiSourceAddressStripAdapter::new("source-address-label-error")
        .map_err(|error| error.to_string())?;
    let mut style = SourceAddressRenderStyle::default();
    style.label_font.size = f32::NAN;
    let mut observed = None;

    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 120.0),
            )),
            ..egui::RawInput::default()
        },
        |ui| observed = Some(adapter.show_with_style(ui, &mut strip, &style)),
    );
    output.textures_delta.clear();
    let error = observed
        .ok_or_else(|| "source-address label error route did not run".to_owned())?
        .err()
        .ok_or_else(|| "non-finite label font must fail rasterization".to_owned())?;
    assert!(matches!(error, EguiSourceAddressStripError::Raster(_)));
    Ok(())
}

impl SourceAddressSubmissionForwarder for Forwarder {
    type Error = Infallible;

    fn forward_submission(
        &mut self,
        submission: katana_ui_core::molecule::structured::source_address_strip::SourceAddressSubmission,
    ) -> Result<(), Self::Error> {
        self.0.push(submission.into_draft());
        Ok(())
    }
}

#[test]
fn actual_egui_button_raster_failures_propagate_through_each_control_route() -> Result<(), String> {
    let mut history = SourceAddressStrip::new(SourceAddressPresentation::new(
        "ソースアドレス",
        "入力",
        "入力",
    ));
    history.set_history(vec![SourceAddressEntry::new(
        SourceAddressPresentation::new("履歴", "履歴", "履歴"),
        b"history",
    )]);
    assert_label_raster_failure(history)?;

    let mut candidates = SourceAddressStrip::new(SourceAddressPresentation::new(
        "ソースアドレス",
        "入力",
        "入力",
    ));
    candidates.set_candidates(vec![SourceAddressEntry::new(
        SourceAddressPresentation::new("候補", "候補", "候補"),
        b"candidate",
    )]);
    assert_label_raster_failure(candidates)?;

    assert_label_raster_failure(SourceAddressStrip::new(SourceAddressPresentation::new(
        "ソースアドレス",
        "入力",
        "入力",
    )))?;
    Ok(())
}
