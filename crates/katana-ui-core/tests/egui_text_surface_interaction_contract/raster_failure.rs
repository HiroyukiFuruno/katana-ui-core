use super::*;

#[test]
fn actual_post_input_emoji_raster_failure_is_returned_without_painting()
-> Result<(), EguiTextSurfaceError> {
    let context = egui::Context::default();
    let mut config = PlatformTextRasterConfig::default();
    config.emoji_candidates.clear();
    config.emoji_candidate_sha256.clear();
    let mut adapter = EguiTextSurfaceAdapter::new(config);
    let text = "A";
    let mut surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("post-input-raster").value(text),
        UiTextSpan::emoji_marked_spans(text, Default::default()),
        TextSurfaceViewport::new(0, 0, SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
    ));

    let first = run_frame(&context, &mut adapter, &mut surface, Vec::new())?;
    let point = center_bounds(first.record.frame.viewport_bounds);
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![pointer_button(point, true)],
    )?;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![pointer_button(point, false)],
    )?;
    assert!(surface.state().text_area.focused);

    let failed = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![egui::Event::Ime(egui::ImeEvent::Commit("⭐️".to_owned()))],
    );
    assert!(matches!(
        failed,
        Err(EguiTextSurfaceError::Raster(
            PlatformTextRasterError::ColorEmojiUnavailable { .. }
        ))
    ));
    Ok(())
}
