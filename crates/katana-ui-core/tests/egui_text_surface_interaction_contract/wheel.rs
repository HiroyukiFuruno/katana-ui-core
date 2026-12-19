use super::*;

#[test]
fn actual_egui_wheel_scroll_moves_the_shared_surface_layout_inside_a_stable_viewport()
-> Result<(), EguiTextSurfaceError> {
    let context = egui::Context::default();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let mut surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("scroll").value("一行目\n二行目\n三行目"),
        UiTextSpan::emoji_marked_spans("一行目\n二行目\n三行目", Default::default()),
        TextSurfaceViewport::new(0, 0, SCREEN_WIDTH as u32, LINE_HEIGHT as u32),
    ));
    let _ = surface.apply_action(katana_ui_core::text_surface::TextSurfaceAction::SetFocus(
        true,
    ));
    let first = run_frame(&context, &mut adapter, &mut surface, Vec::new())?;
    let scrolled = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![
            egui::Event::PointerMoved(egui::pos2(TEXT_START_X, TEXT_Y)),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, LINE_HEIGHT),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: egui::Modifiers::default(),
            },
        ],
    )?;

    let offset = surface.state().scroll_y;
    assert!(offset > 0);
    assert!(scrolled.events.contains(&TextSurfaceEvent::Scrolled {
        scroll_x: 0,
        scroll_y: offset,
    }));
    assert_eq!(
        first.record.frame.surface_bounds,
        scrolled.record.frame.surface_bounds
    );
    assert_eq!(
        first.record.frame.viewport_bounds,
        scrolled.record.frame.viewport_bounds
    );
    assert_eq!(
        scrolled.record.frame.content_bounds.y,
        first.record.frame.content_bounds.y.saturating_sub(offset),
    );
    assert_eq!(
        scrolled.record.frame.content_bounds.y,
        scrolled.record.texture_bounds.y
    );
    assert_eq!(offset, surface.state().scroll_y);
    Ok(())
}

#[test]
fn actual_egui_wheel_scroll_clamps_to_content_extents_without_moving_the_viewport()
-> Result<(), EguiTextSurfaceError> {
    let context = egui::Context::default();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let mut surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("scroll-bounds").value("一行目\n二行目\n三行目"),
        UiTextSpan::emoji_marked_spans("一行目\n二行目\n三行目", Default::default()),
        TextSurfaceViewport::new(0, 0, SCREEN_WIDTH as u32, LINE_HEIGHT as u32),
    ));
    let _ = surface.apply_action(katana_ui_core::text_surface::TextSurfaceAction::SetFocus(
        true,
    ));
    let first = run_frame_with_screen_rect(
        &context,
        &mut adapter,
        &mut surface,
        Vec::new(),
        egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(SCREEN_WIDTH, SCROLL_SCREEN_HEIGHT),
        ),
    )?;
    let lower = run_frame_with_screen_rect(
        &context,
        &mut adapter,
        &mut surface,
        vec![egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, 4_000.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::default(),
        }],
        egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(SCREEN_WIDTH, SCROLL_SCREEN_HEIGHT),
        ),
    )?;
    let maximum_y = i32::try_from(
        lower
            .record
            .frame
            .content_bounds
            .height
            .saturating_sub(lower.record.frame.viewport_bounds.height),
    )
    .unwrap_or(i32::MAX);

    assert!(maximum_y > 0);
    assert_eq!(maximum_y, surface.state().scroll_y);
    assert!(lower.events.contains(&TextSurfaceEvent::Scrolled {
        scroll_x: 0,
        scroll_y: maximum_y,
    }));
    assert_eq!(
        first.record.frame.surface_bounds,
        lower.record.frame.surface_bounds
    );
    assert_eq!(
        first.record.frame.viewport_bounds,
        lower.record.frame.viewport_bounds
    );

    let upper = run_frame_with_screen_rect(
        &context,
        &mut adapter,
        &mut surface,
        vec![egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -4_000.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::default(),
        }],
        egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(SCREEN_WIDTH, SCROLL_SCREEN_HEIGHT),
        ),
    )?;

    assert_eq!(0, surface.state().scroll_y);
    assert!(upper.events.contains(&TextSurfaceEvent::Scrolled {
        scroll_x: 0,
        scroll_y: 0,
    }));
    assert_eq!(
        first.record.frame.content_bounds.y,
        upper.record.frame.content_bounds.y
    );
    Ok(())
}
