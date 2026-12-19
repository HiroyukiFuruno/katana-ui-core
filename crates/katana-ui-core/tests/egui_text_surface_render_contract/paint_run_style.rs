use super::*;

#[test]
fn invalid_gutter_svg_is_returned_through_the_real_paint_plan() {
    let context = egui::Context::default();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let text = "svg failure";
    let mut row = TextSurfaceGutterRow::new(0, "1").marker_id("invalid-svg");
    row.icon = Some(UiIconProps::new("<svg"));
    let mut surface = TextSurface::new(
        TextSurfaceProps::new(
            TextArea::new("invalid-svg").value(text),
            UiTextSpan::emoji_marked_spans(text, Default::default()),
            TextSurfaceViewport::new(0, 0, SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
        )
        .gutter(TextSurfaceGutter::new(GUTTER_WIDTH).row(row)),
    );

    assert!(matches!(
        run_frame(&context, &mut adapter, &mut surface, Vec::new()),
        Err(EguiTextSurfaceError::Svg(_))
    ));
}

#[test]
fn actual_accesskit_text_run_bounds_follow_the_scrolled_surface_layout() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let text = "一行目\n二行目\n三行目";
    let mut surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("accesskit-scroll").value(text),
        UiTextSpan::emoji_marked_spans(text, Default::default()),
        TextSurfaceViewport::new(0, 0, SCREEN_WIDTH as u32, LINE_HEIGHT as u32),
    ));
    let _ = surface.apply_action(TextSurfaceAction::SetFocus(true));
    let _ = run_frame(&context, &mut adapter, &mut surface, Vec::new())
        .expect("the initial accessible text surface did not render");

    let mut render_result = None;
    let mut full_output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(SCREEN_WIDTH, SCREEN_HEIGHT),
            )),
            events: vec![egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, 4_000.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: egui::Modifiers::default(),
            }],
            ..egui::RawInput::default()
        },
        |ui| {
            render_result = Some(adapter.show(ui, &mut surface, &raster_style(), &paint_style()));
        },
    );
    full_output.textures_delta.clear();
    let rendered = render_result
        .expect("the scrolled accessible text surface did not produce a result")
        .expect("the scrolled accessible text surface did not render");
    assert!(surface.state().scroll_y > 0);
    let Some(update) = full_output.platform_output.accesskit_update else {
        panic!("the scrolled text surface did not emit an AccessKit tree update");
    };
    let third_line = update
        .nodes
        .iter()
        .map(|(_, node)| node)
        .find(|node| {
            node.role() == egui::accesskit::Role::TextRun && node.value() == Some("三行目")
        })
        .expect("the visible scrolled line did not expose a TextRun node");
    let bounds = third_line
        .bounds()
        .expect("the visible scrolled TextRun did not expose bounds");
    let viewport = rendered.record.frame.viewport_bounds;
    assert_eq!(f64::from(viewport.x), bounds.x0);
    assert_eq!(f64::from(viewport.y), bounds.y0);
    assert!(bounds.x1 > bounds.x0);
    assert!(bounds.x1 <= f64::from(viewport.x.saturating_add_unsigned(viewport.width)));
    assert!(bounds.y1 <= f64::from(viewport.y.saturating_add_unsigned(viewport.height)));
}

pub(super) fn raster_style() -> TextSurfaceRasterStyle {
    TextSurfaceRasterStyle::new(
        FontToken {
            name: "editor".to_string(),
            family: FontFamily::Monospace,
            size: FONT_SIZE,
            weight: FONT_WEIGHT,
        },
        TEXT_COLOR,
        LINE_HEIGHT,
    )
}

pub(super) fn paint_style() -> TextSurfacePaintStyle {
    TextSurfacePaintStyle {
        background_rgba: BACKGROUND_COLOR,
        gutter_background_rgba: GUTTER_COLOR,
        gutter_paints: vec![
            TextSurfaceGutterPaint::new("active-line", TEXT_COLOR).background([48, 64, 88, 255]),
        ],
        selection_rgba: SELECTION_COLOR,
        preedit_rgba: PREEDIT_COLOR,
        caret_rgba: CARET_COLOR,
        annotation_paints: Vec::new(),
    }
}

pub(super) fn run_frame(
    context: &egui::Context,
    adapter: &mut EguiTextSurfaceAdapter,
    surface: &mut TextSurface,
    events: Vec<egui::Event>,
) -> Result<
    katana_ui_core::egui::text_surface::EguiTextSurfaceOutput,
    katana_ui_core::egui::text_surface::EguiTextSurfaceError,
> {
    let mut result = None;
    let mut full_output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(SCREEN_WIDTH, SCREEN_HEIGHT),
            )),
            events,
            ..egui::RawInput::default()
        },
        |ui| {
            result = Some(adapter.show(ui, surface, &raster_style(), &paint_style()));
        },
    );
    full_output.textures_delta.clear();
    result.ok_or(katana_ui_core::egui::text_surface::EguiTextSurfaceError::FrameNotProduced)?
}
