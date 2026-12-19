use super::*;

pub(super) fn scroll_bytes_and_relative(
    context: &egui::Context,
    adapter: &mut EguiTextSurfaceAdapter,
    surface: &mut TextSurface,
    source: &str,
) -> Result<(), EguiTextSurfaceError> {
    let star_start = source.find("⭐️").expect("VS16 star source offset");
    let star_end = star_start + "⭐️".len();
    let mut byte_offset_presentation = TextSurfacePresentation::from_props(surface.props());
    byte_offset_presentation.scroll_request = Some(TextSurfaceScrollRequest::new(
        TextSurfaceScrollRequestToken::new("byte-offset"),
        TextSurfaceScrollTarget::ByteOffset {
            byte_offset: star_start,
        },
        TextSurfaceScrollAlignment::Start,
    ));
    assert!(surface.synchronize_presentation(byte_offset_presentation));
    let byte_offset = run_frame_with_screen_rect(
        context,
        adapter,
        surface,
        Vec::new(),
        egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(SCREEN_WIDTH, SCROLL_SCREEN_HEIGHT),
        ),
    )?;
    assert!(byte_offset.events.iter().any(|event| matches!(
        event, TextSurfaceEvent::ScrollRequestAcknowledged(value) if value.token.as_str() == "byte-offset" && value.target_bounds.is_some()
    )));
    let mut byte_presentation = TextSurfacePresentation::from_props(surface.props());
    byte_presentation.scroll_request = Some(TextSurfaceScrollRequest::new(
        TextSurfaceScrollRequestToken::new("byte-range"),
        TextSurfaceScrollTarget::ByteRange {
            byte_start: star_start,
            byte_end: star_end,
        },
        TextSurfaceScrollAlignment::Center,
    ));
    assert!(surface.synchronize_presentation(byte_presentation));
    let byte_range = run_frame_with_screen_rect(
        context,
        adapter,
        surface,
        Vec::new(),
        egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(SCREEN_WIDTH, SCROLL_SCREEN_HEIGHT),
        ),
    )?;
    assert!(byte_range.events.iter().any(|event| matches!(
        event, TextSurfaceEvent::ScrollRequestAcknowledged(value) if value.token.as_str() == "byte-range" && value.target_bounds.is_some()
    )));
    assert!(!byte_range.record.frame.visible_logical_rows.is_empty());

    let before_relative_y = surface.state().scroll_y;
    let mut relative_presentation = TextSurfacePresentation::from_props(surface.props());
    relative_presentation.scroll_request = Some(TextSurfaceScrollRequest::new(
        TextSurfaceScrollRequestToken::new("relative"),
        TextSurfaceScrollTarget::RelativePixels {
            delta_x: 0.into(),
            delta_y: 20.6.into(),
        },
        TextSurfaceScrollAlignment::Nearest,
    ));
    assert!(surface.synchronize_presentation(relative_presentation));
    let relative = run_frame_with_screen_rect(
        context,
        adapter,
        surface,
        Vec::new(),
        egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(SCREEN_WIDTH, SCROLL_SCREEN_HEIGHT),
        ),
    )?;
    assert!(
        surface.state().scroll_y <= surface.state().scroll_bounds.expect("adapter bounds").max_y
    );
    assert!(relative.events.iter().any(|event| matches!(
        event, TextSurfaceEvent::ScrollRequestAcknowledged(value) if value.token.as_str() == "relative" && value.target_bounds.is_none() && value.scroll_y == surface.state().scroll_y
    )));
    assert!(surface.state().scroll_y >= before_relative_y);
    assert_eq!(64, relative.artifact.frame_record_hash.len());
    assert_eq!(64, relative.artifact.paint_plan_hash.len());

    Ok(())
}
