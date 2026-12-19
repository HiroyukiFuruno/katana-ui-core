use super::artifact_model::EguiTextSurfaceError;

use super::model::SharedTextMetrics;

use super::model::TextSurfaceRasterStyle;

use crate::render_model::{UiRect, UiTextSpan, UiTextSpanStyle};

use crate::text_raster::{
    PlatformTextMetricsRequest, PlatformTextRaster, PlatformTextRasterRequest,
    PlatformTextRasterizer,
};

use crate::text_surface::{
    TextSurface, TextSurfaceGraphemeBox, TextSurfaceLayout, TextSurfacePoint,
};

use crate::theme::FontFamily;

pub(super) struct RasterFrame {
    pub raster: PlatformTextRaster,
    pub identity: String,
}

fn empty_layout(
    identity: String,
    surface: &TextSurface,
    origin: TextSurfacePoint,
) -> TextSurfaceLayout {
    let bounds = UiRect::new(
        origin.x,
        origin.y,
        1,
        surface.props().viewport.height.max(1),
    );
    TextSurfaceLayout::from_grapheme_boxes(
        identity,
        bounds,
        String::new(),
        vec![TextSurfaceGraphemeBox {
            grapheme_index: 0,
            byte_start: 0,
            byte_end: 0,
            bounds,
        }],
    )
}

fn composed_layout(
    raster: &PlatformTextRaster,
    surface: &TextSurface,
    origin: TextSurfacePoint,
    identity: String,
) -> crate::text_surface::TextSurfaceLayout {
    let state = &surface.state().text_area;
    let Some(composition) = state.composition.as_ref() else {
        return raster.text_surface_layout(identity, origin);
    };
    raster.text_surface_layout_with_composition(
        identity,
        origin,
        state.selection.start,
        state.selection.end,
        &composition.preedit,
        composition.caret,
    )
}

#[cfg(test)]
#[path = "raster_tests.rs"]
mod tests;

#[path = "raster/rasterize_surface.rs"]
mod rasterize_surface;
#[cfg(test)]
use rasterize_surface::composed_text;
pub(super) use rasterize_surface::{
    layout_for_surface, rasterize_gutter_label, rasterize_placeholder, rasterize_surface,
};
