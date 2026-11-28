use super::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostRoot,
    EguiTextCommandSurfaceRootFactory,
};
use crate::atom::TextArea;
use crate::egui::text_command_surface::{
    EguiTextCommandSurfacePresentation, KucDialogControls, KucDialogTarget,
    SearchHighlightProjection, SearchResultMode, SearchResultProjection, SearchResultRow,
    SelectionDialogProjection, SelectionDialogProjectionLease, TextCommandSurfaceStyle,
};
use crate::render_model::{UiStateId, UiTextSpan, UiTextSpanStyle};
use crate::text_raster::{
    PlatformTextRasterConfig, PlatformTextRasterRequest, PlatformTextRasterizer,
};
use crate::text_surface::{
    TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

#[path = "search_highlight_pixel_tests/pixels.rs"]
mod pixels;
#[path = "search_highlight_pixel_tests/render.rs"]
mod render;
use pixels::PixelEvidence;
use render::RenderEvidence;

const RESULT_TEXT_PADDING_X: f32 = 8.0;
const RESULT_TEXT_PADDING_Y: f32 = 6.0;
const SETTLE_FRAMES: usize = 3;
const HIGHLIGHT_LOGICAL_RANGES: [(usize, usize); 1] = [(3, 6)];

const WIDTH: u32 = 900;
const HEIGHT: u32 = 640;

fn target(value: u8) -> KucDialogTarget {
    KucDialogTarget::from_opaque_bytes([value])
}
fn controls() -> KucDialogControls {
    KucDialogControls {
        cancel: "取消".into(),
        select: "選択".into(),
        search: "検索".into(),
        include: "含む".into(),
        exclude: "除く".into(),
        clear_history: "消去".into(),
        delete_history: "削除".into(),
        empty: "空".into(),
    }
}
fn root(style: TextCommandSurfaceStyle) -> EguiTextCommandSurfaceHostRoot {
    let surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("body"),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, WIDTH, HEIGHT),
    ));
    let presentation = EguiTextCommandSurfacePresentation {
        text_state_id: Some(UiStateId::new("body")),
        text: TextSurfacePresentation::from_props(surface.props()),
        toolbar: None,
        floating: None,
        search: None,
        context_menu: None,
    };
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        1,
        b"highlight-pixels",
        presentation,
        style,
    )
    .unwrap();
    EguiTextCommandSurfaceRootFactory::new()
        .retain(token)
        .unwrap()
}
fn lease(revision: u64, query: &str, rows: Vec<SearchResultRow>) -> SelectionDialogProjectionLease {
    let mode = SearchResultMode {
        target: target(1),
        label: "query".into(),
        query: query.into(),
        include: None,
        exclude: None,
        options: vec![],
        history: vec![],
        results: rows,
        searched: true,
    };
    SelectionDialogProjectionLease::new(
        revision,
        "検索",
        controls(),
        SelectionDialogProjection::Search(SearchResultProjection {
            modes: vec![mode],
            active_mode: target(1),
        }),
    )
    .unwrap()
}

#[test]
fn public_root_highlighted_color_glyph_matches_metrics_and_hit_test() {
    let style = TextCommandSurfaceStyle::standard().unwrap();
    let (frame, full, projected) = RenderEvidence::render_highlighted_root(&style);
    let logical = HIGHLIGHT_LOGICAL_RANGES;
    let nodes = &full.platform_output.accesskit_update.unwrap().nodes;
    let bounds = nodes
        .iter()
        .find_map(|(_, node)| {
            (node.label() == Some("⭐️"))
                .then(|| node.bounds())
                .flatten()
        })
        .unwrap();
    let raster = rasterize_highlight(&style, bounds);
    assert_eq!(raster.text, "⭐️");
    assert_eq!(projected.logical_ranges(), &logical);
    let glyph = raster
        .grapheme_bounds
        .iter()
        .find(|g| g.byte_start == 0 && g.byte_end == 6)
        .unwrap();
    assert!(glyph.width > 0.0 && glyph.height > 0.0);
    let hit = raster
        .hit_test(glyph.x + glyph.width / 2.0, glyph.y + glyph.height / 2.0)
        .unwrap();
    assert_eq!((hit.byte_start, hit.byte_end), (0, 6));
    PixelEvidence::assert_matches(&frame, &style, bounds, &raster, glyph);
}

fn rasterize_highlight(
    style: &TextCommandSurfaceStyle,
    bounds: egui::accesskit::Rect,
) -> crate::text_raster::PlatformTextRaster {
    let spans = UiTextSpan::emoji_marked_spans(
        "⭐️",
        UiTextSpanStyle {
            bold: true,
            highlight: true,
            color_rgba: style.text_paint.caret_rgba,
            ..Default::default()
        },
    );
    let mut rasterizer = PlatformTextRasterizer::new(PlatformTextRasterConfig::default());
    rasterizer
        .rasterize(&PlatformTextRasterRequest {
            spans,
            font: style.text_raster.font.clone(),
            fallback_color_rgba: style.text_raster.fallback_color_rgba,
            line_height_px: style.text_raster.line_height_px,
            max_width_px: Some((bounds.x1 - bounds.x0) as f32 - RESULT_TEXT_PADDING_X * 2.0),
            scale_factor: 1.0,
        })
        .unwrap()
}
