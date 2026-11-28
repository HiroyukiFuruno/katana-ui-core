use super::super::super::artifact_model::EguiTextSurfaceError;
use super::super::super::controlled_scroll::{
    synchronize_scroll_bounds, synchronize_scroll_request,
};
use super::super::super::model::{EguiTextSurfaceAdapter, TextSurfaceRasterStyle};
use super::super::super::raster::layout_for_surface;
use super::RenderContext;
use super::before_input::{layout_origin, stabilized_raster, viewport_bounds};
use crate::text_surface::{TextSurface, TextSurfaceScrollRequestResult, TextSurfaceViewportSizing};

impl RenderContext {
    pub(super) fn refresh_after_input(
        &mut self,
        adapter: &mut EguiTextSurfaceAdapter,
        surface: &mut TextSurface,
        raster_style: &TextSurfaceRasterStyle,
    ) -> Result<Option<TextSurfaceScrollRequestResult>, EguiTextSurfaceError> {
        let (gutter_width, content_width, raster_frame) = stabilized_raster(
            adapter,
            surface,
            raster_style,
            self.surface_width,
            self.scale_factor,
            self.gutter_width,
        )?;
        self.gutter_width = gutter_width;
        self.content_width = content_width;
        self.raster_frame = raster_frame;
        self.viewport_bounds = viewport_bounds(self.surface_bounds, self.gutter_width);
        synchronize_scroll_bounds(surface, &self.raster_frame, self.viewport_bounds);
        self.synchronize_viewport_size(surface);
        let scroll_request = synchronize_scroll_request(
            surface,
            &self.raster_frame,
            self.viewport_bounds,
            self.scale_factor,
        );
        self.layout = layout_for_surface(
            &self.raster_frame,
            surface,
            layout_origin(surface, self.viewport_bounds),
        );
        self.frame =
            surface.frame_with_bounds(&self.layout, self.surface_bounds, self.viewport_bounds);
        Ok(scroll_request)
    }

    fn synchronize_viewport_size(&self, surface: &mut TextSurface) {
        if surface.props().viewport_sizing == TextSurfaceViewportSizing::AdapterMeasured {
            let _ = surface.synchronize_measured_viewport_size(
                self.viewport_bounds.width,
                self.viewport_bounds.height,
            );
        }
    }
}
