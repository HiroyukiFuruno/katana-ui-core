use super::super::super::artifact_model::{EguiTextSurfaceError, ui_rect};
use super::super::super::controlled_scroll::synchronize_scroll_bounds;
use super::super::super::measurement::surface_extent_for_ui;
use super::super::super::model::{EguiTextSurfaceAdapter, TextSurfaceRasterStyle};
use super::super::super::raster::layout_for_surface;
use super::RenderContext;
use crate::render_model::UiRect;
use crate::text_surface::{TextSurface, TextSurfacePoint};

impl RenderContext {
    pub(super) fn before_input(
        adapter: &mut EguiTextSurfaceAdapter,
        ui: &mut egui::Ui,
        surface: &mut TextSurface,
        raster_style: &TextSurfaceRasterStyle,
    ) -> Result<Self, EguiTextSurfaceError> {
        let (surface_width, surface_height) = surface_extent_for_ui(ui, surface);
        let scale_factor = ui.ctx().pixels_per_point();
        let configured_gutter_width = surface
            .props()
            .gutter
            .as_ref()
            .map_or(0, |gutter| gutter.width);
        let (gutter_width, content_width, raster_frame) = stabilized_raster(
            adapter,
            surface,
            raster_style,
            surface_width,
            scale_factor,
            configured_gutter_width,
        )?;
        let (bounds, response) = ui.allocate_exact_size(
            egui::vec2(surface_width, surface_height),
            egui::Sense::click_and_drag(),
        );
        let surface_bounds = ui_rect(bounds);
        let viewport_bounds = viewport_bounds(surface_bounds, gutter_width);
        synchronize_scroll_bounds(surface, &raster_frame, viewport_bounds);
        let layout = layout_for_surface(
            &raster_frame,
            surface,
            layout_origin(surface, viewport_bounds),
        );
        let frame = surface.frame_with_bounds(&layout, surface_bounds, viewport_bounds);
        Ok(Self {
            surface_width,
            scale_factor,
            gutter_width,
            content_width,
            response,
            surface_bounds,
            viewport_bounds,
            raster_frame,
            layout,
            frame,
            pointer_exclusion_bounds: std::mem::take(&mut adapter.pointer_exclusion_bounds),
            pending_focus_request: (!ui.is_sizing_pass())
                .then(|| adapter.pending_focus_request.take())
                .flatten(),
        })
    }
}

pub(super) fn stabilized_raster(
    adapter: &mut EguiTextSurfaceAdapter,
    surface: &TextSurface,
    raster_style: &TextSurfaceRasterStyle,
    surface_width: f32,
    scale_factor: f32,
    mut gutter_width: u32,
) -> Result<(u32, f32, super::super::super::raster::RasterFrame), EguiTextSurfaceError> {
    let mut content_width = (surface_width - gutter_width as f32).max(1.0);
    let mut raster_frame = adapter.raster(surface, raster_style, content_width, scale_factor)?;
    if surface.has_controlled_automatic_gutter() {
        for _ in 0..2 {
            let measured_width =
                adapter.gutter(&raster_frame, surface, raster_style, scale_factor)?;
            if measured_width == gutter_width {
                break;
            }
            gutter_width = measured_width;
            content_width = (surface_width - gutter_width as f32).max(1.0);
            raster_frame = adapter.raster(surface, raster_style, content_width, scale_factor)?;
        }
    }
    Ok((gutter_width, content_width, raster_frame))
}

pub(super) fn viewport_bounds(surface_bounds: UiRect, gutter_width: u32) -> UiRect {
    UiRect::new(
        surface_bounds.x.saturating_add(gutter_width as i32),
        surface_bounds.y,
        surface_bounds.width.saturating_sub(gutter_width),
        surface_bounds.height,
    )
}

pub(super) fn layout_origin(surface: &TextSurface, viewport_bounds: UiRect) -> TextSurfacePoint {
    TextSurfacePoint::new(
        viewport_bounds.x.saturating_sub(surface.state().scroll_x),
        viewport_bounds.y.saturating_sub(surface.state().scroll_y),
    )
}
