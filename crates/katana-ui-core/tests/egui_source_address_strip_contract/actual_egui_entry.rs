use super::*;

pub(super) fn assert_entry_raster_failure(
    mut strip: SourceAddressStrip,
    history: bool,
) -> Result<(), String> {
    if history {
        strip
            .apply_action(SourceAddressAction::OpenHistory)
            .ok_or_else(|| "history must open before entry rendering".to_owned())?;
    } else {
        strip
            .apply_action(SourceAddressAction::OpenCandidates)
            .ok_or_else(|| "candidates must open before entry rendering".to_owned())?;
    }
    let context = egui::Context::default();
    let mut adapter = EguiSourceAddressStripAdapter::new("source-address-entry-error")
        .map_err(|error| error.to_string())?;
    let mut style = SourceAddressRenderStyle::default();
    style.label_font.size = 14.0;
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
        .ok_or_else(|| "source-address entry error route did not run".to_owned())?
        .err()
        .ok_or_else(|| "empty entry label must fail rasterization".to_owned())?;
    assert!(matches!(error, EguiSourceAddressStripError::Raster(_)));
    Ok(())
}

#[test]
fn actual_egui_entry_raster_failures_propagate_for_history_and_candidates() -> Result<(), String> {
    let mut history = SourceAddressStrip::new(SourceAddressPresentation::new(
        "ソースアドレス",
        "入力",
        "入力",
    ));
    history.set_history(vec![SourceAddressEntry::new(
        SourceAddressPresentation::new("", "空の履歴", "空の履歴"),
        b"history",
    )]);
    assert_entry_raster_failure(history, true)?;

    let mut candidates = SourceAddressStrip::new(SourceAddressPresentation::new(
        "ソースアドレス",
        "入力",
        "入力",
    ));
    candidates.set_candidates(vec![SourceAddressEntry::new(
        SourceAddressPresentation::new("", "空の候補", "空の候補"),
        b"candidate",
    )]);
    assert_entry_raster_failure(candidates, false)?;
    Ok(())
}

#[test]
fn actual_egui_history_can_open_and_close_via_accesskit() -> Result<(), String> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiSourceAddressStripAdapter::new("source-address-history-toggle")
        .map_err(|error| error.to_string())?;
    let mut strip = strip();

    let (initial, _) = frame(&context, &mut adapter, &mut strip)?;
    let open = accesskit_button(&initial, "履歴を開く")?;
    let (_, open_receipt) = frame_with_events(
        &context,
        &mut adapter,
        &mut strip,
        vec![accesskit_click(open)],
    )?;
    assert!(
        open_receipt
            .event_classes()
            .contains(&SourceAddressFrameEventClass::HistoryOpened)
    );
    assert!(strip.history_open());

    let (opened, _) = frame(&context, &mut adapter, &mut strip)?;
    let close = accesskit_button(&opened, "履歴を閉じる")?;
    let (_, close_receipt) = frame_with_events(
        &context,
        &mut adapter,
        &mut strip,
        vec![accesskit_click(close)],
    )?;
    assert!(
        close_receipt
            .event_classes()
            .contains(&SourceAddressFrameEventClass::HistoryClosed)
    );
    assert!(!strip.history_open());
    Ok(())
}

#[test]
fn actual_egui_candidates_can_open_and_close_via_accesskit() -> Result<(), String> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiSourceAddressStripAdapter::new("source-address-candidates-toggle")
        .map_err(|error| error.to_string())?;
    let mut strip = strip();

    let (initial, _) = frame(&context, &mut adapter, &mut strip)?;
    let open = accesskit_button(&initial, "候補を開く")?;
    let (_, open_receipt) = frame_with_events(
        &context,
        &mut adapter,
        &mut strip,
        vec![accesskit_click(open)],
    )?;
    assert!(
        open_receipt
            .event_classes()
            .contains(&SourceAddressFrameEventClass::CandidatesOpened)
    );
    assert!(strip.candidates_open());

    let (opened, _) = frame(&context, &mut adapter, &mut strip)?;
    let close = accesskit_button(&opened, "候補を閉じる")?;
    let (_, close_receipt) = frame_with_events(
        &context,
        &mut adapter,
        &mut strip,
        vec![accesskit_click(close)],
    )?;
    assert!(
        close_receipt
            .event_classes()
            .contains(&SourceAddressFrameEventClass::CandidatesClosed)
    );
    assert!(!strip.candidates_open());
    Ok(())
}
