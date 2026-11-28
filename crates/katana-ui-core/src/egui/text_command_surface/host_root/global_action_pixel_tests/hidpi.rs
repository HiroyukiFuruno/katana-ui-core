use super::*;

const TEXT_INSET: f32 = 10.0;
const ALPHA_INDEX: usize = 3;
const OPAQUE_ALPHA: u16 = 255;

fn rasterize_label(
    label: &str,
    scale: f32,
    style: &TextCommandSurfaceStyle,
) -> crate::text_raster::PlatformTextRaster {
    crate::text_raster::PlatformTextRasterizer::new(
        crate::text_raster::PlatformTextRasterConfig::default(),
    )
    .rasterize(&crate::text_raster::PlatformTextRasterRequest {
        spans: crate::render_model::UiTextSpan::emoji_marked_spans(
            label,
            crate::render_model::UiTextSpanStyle {
                color_rgba: style.chrome_raster.text_color_rgba,
                ..Default::default()
            },
        ),
        font: style.chrome_raster.font.clone(),
        fallback_color_rgba: style.chrome_raster.text_color_rgba,
        line_height_px: style.chrome_raster.line_height_px,
        max_width_px: None,
        scale_factor: scale,
    })
    .expect("expected platform raster")
}

fn logical_dimensions(raster: &crate::text_raster::PlatformTextRaster, scale: f32) -> (u32, u32) {
    (
        (raster.width as f32 / scale).ceil().max(1.0) as u32,
        (raster.height as f32 / scale).ceil().max(1.0) as u32,
    )
}

fn text_rect(row: egui::Rect, logical_size: (u32, u32)) -> egui::Rect {
    let (width, height) = logical_size;
    let x = (row.min.x + TEXT_INSET).round();
    let y = (row.center().y - height as f32 / 2.0).round();
    egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(width as f32, height as f32))
}

fn assert_text_fits_row(row: egui::Rect, text: egui::Rect) {
    assert!(text.min.x >= row.min.x && text.max.x <= row.max.x);
    assert!(text.min.y >= row.min.y && text.max.y <= row.max.y);
}

fn raster_pixel(
    raster: &crate::text_raster::PlatformTextRaster,
    text: egui::Rect,
    target_x: i32,
    target_y: i32,
) -> [u8; RGBA_CHANNELS] {
    let logical_width = text.width() as usize;
    let logical_height = text.height() as usize;
    let source_x = ((target_x - text.min.x as i32) as usize * raster.width) / logical_width;
    let source_y = ((target_y - text.min.y as i32) as usize * raster.height) / logical_height;
    raster.rgba_pixels[source_y * raster.width + source_x]
}

fn alpha_blend(
    source: [u8; RGBA_CHANNELS],
    background: [u8; RGBA_CHANNELS],
) -> [u8; RGBA_CHANNELS] {
    let alpha = u16::from(source[ALPHA_INDEX]);
    [
        ((u16::from(source[0]) * alpha + u16::from(background[0]) * (OPAQUE_ALPHA - alpha))
            / OPAQUE_ALPHA) as u8,
        ((u16::from(source[1]) * alpha + u16::from(background[1]) * (OPAQUE_ALPHA - alpha))
            / OPAQUE_ALPHA) as u8,
        ((u16::from(source[2]) * alpha + u16::from(background[2]) * (OPAQUE_ALPHA - alpha))
            / OPAQUE_ALPHA) as u8,
        OPAQUE_ALPHA as u8,
    ]
}

fn expected_pixel(
    raster: &crate::text_raster::PlatformTextRaster,
    text: egui::Rect,
    background: [u8; RGBA_CHANNELS],
    target_x: i32,
    target_y: i32,
) -> [u8; RGBA_CHANNELS] {
    if text.min.x <= (target_x as f32)
        && (target_x as f32) < text.max.x
        && text.min.y <= (target_y as f32)
        && (target_y as f32) < text.max.y
    {
        alpha_blend(raster_pixel(raster, text, target_x, target_y), background)
    } else {
        background
    }
}

fn assert_row_text_matches_raster(
    frame: &Pixels,
    row: egui::Rect,
    label: &str,
    scale: f32,
    style: &TextCommandSurfaceStyle,
) {
    let raster = rasterize_label(label, scale, style);
    assert_eq!(raster.rgba_pixels.len(), raster.width * raster.height);
    let text = text_rect(row, logical_dimensions(&raster, scale));
    assert_text_fits_row(row, text);
    let row_x = row.min.x as i32;
    let row_y = row.min.y as i32;
    let row_width = row.width() as i32;
    let row_height = row.height() as i32;
    let background = style.chrome_paint.action_rgba;
    assert_eq!(
        u16::from(background[ALPHA_INDEX]),
        OPAQUE_ALPHA,
        "row background must be opaque"
    );
    let mut ink_pixels = 0;
    for target_y in row_y..row_y + row_height {
        for target_x in row_x..row_x + row_width {
            let expected = expected_pixel(&raster, text, background, target_x, target_y);
            let actual = pixel(frame, target_x, target_y);
            assert_eq!(
                actual, expected,
                "RGBA mismatch at ({target_x}, {target_y}) for {label:?} at {scale}x"
            );
            ink_pixels += usize::from(actual != background);
        }
    }
    assert!(ink_pixels > 0, "expected visible raster ink for {label:?}");
}

fn assert_matching_trigger_layout(one_x: &Pixels, two_x: &Pixels) {
    assert_eq!(one_x.trigger.width(), two_x.trigger.width());
    assert_eq!(one_x.trigger.height(), 28.0);
    assert_eq!(two_x.trigger.height(), 28.0);
}

fn open_menu(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    scale: f32,
    center: egui::Pos2,
) -> Pixels {
    frame(context, root, primary_click_events(center), scale)
}

fn assert_action_layout(action: egui::Rect, trigger: egui::Rect) {
    assert_eq!(action.width(), trigger.width());
    assert_eq!(action.height(), 28.0);
}

#[test]
fn global_menu_keeps_logical_layout_and_ink_bounds_at_two_x() {
    let context = egui::Context::default();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1))
        .expect("root");
    let one_x = frame(&context, &mut root, Vec::new(), 1.0);
    let two_x = frame(&context, &mut root, Vec::new(), 2.0);
    assert_eq!(context.pixels_per_point(), 2.0);

    assert_matching_trigger_layout(&one_x, &two_x);

    let opened = open_menu(&context, &mut root, 2.0, two_x.trigger.center());
    let action = opened.action.expect("2x trigger hit opens action row");
    assert_action_layout(action, two_x.trigger);

    let style = TextCommandSurfaceStyle::standard().expect("style");
    assert_row_text_matches_raster(&one_x, one_x.trigger, "Global actions", 1.0, &style);
    assert_row_text_matches_raster(&two_x, two_x.trigger, "Global actions", 2.0, &style);
    let mut root_one_x = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1))
        .expect("1x root");
    let opened_one_x = open_menu(&context, &mut root_one_x, 1.0, one_x.trigger.center());
    let one_x_action = opened_one_x.action.expect("1x action row");
    assert_row_text_matches_raster(&opened_one_x, one_x_action, "Pixel action", 1.0, &style);
    assert_row_text_matches_raster(&opened, action, "Pixel action", 2.0, &style);
}
