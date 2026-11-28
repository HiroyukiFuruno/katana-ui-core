use super::super::super::artifact_model::EguiTextSurfaceError;
use super::super::super::events::{
    OrderedKeyboardInput, OrderedKeyboardRouting, TextSurfaceInteraction,
};
use super::super::super::model::{
    EguiTextSurfaceAdapter, EguiTextSurfaceInputPolicy, TextSurfaceRasterStyle,
};
use super::super::super::raster::layout_for_surface;
use super::RenderContext;
use super::before_input::layout_origin;
use crate::text_surface::{TextSurface, TextSurfaceEvent};

impl EguiTextSurfaceAdapter {
    pub(super) fn dispatch_input(
        &mut self,
        ui: &mut egui::Ui,
        surface: &mut TextSurface,
        raster_style: &TextSurfaceRasterStyle,
        input_policy: &EguiTextSurfaceInputPolicy,
        ordered: Option<&mut dyn OrderedKeyboardInput>,
        render: &RenderContext,
    ) -> Result<Vec<TextSurfaceEvent>, EguiTextSurfaceError> {
        let Some(ordered) = ordered else {
            return Ok(TextSurfaceInteraction::apply_interactions(
                ui,
                &render.response,
                surface,
                &render.layout,
                &render.frame,
                input_policy,
                render.pending_focus_request,
                &render.pointer_exclusion_bounds,
            ));
        };
        self.dispatch_ordered_input(ui, surface, raster_style, input_policy, ordered, render)
    }

    fn dispatch_ordered_input(
        &mut self,
        ui: &mut egui::Ui,
        surface: &mut TextSurface,
        raster_style: &TextSurfaceRasterStyle,
        input_policy: &EguiTextSurfaceInputPolicy,
        ordered: &mut dyn OrderedKeyboardInput,
        render: &RenderContext,
    ) -> Result<Vec<TextSurfaceEvent>, EguiTextSurfaceError> {
        let mut refresh_error = None;
        let mut refresh = |surface: &TextSurface| {
            self.refresh_layout(surface, raster_style, render, &mut refresh_error)
        };
        let events = TextSurfaceInteraction::apply_interactions_ordered(
            ui,
            &render.response,
            surface,
            &render.layout,
            &render.frame,
            input_policy,
            render.pending_focus_request,
            &render.pointer_exclusion_bounds,
            OrderedKeyboardRouting {
                handler: Some(ordered),
                refresh: &mut refresh,
            },
        );
        refresh_error.map_or(Ok(events), Err)
    }

    fn refresh_layout(
        &mut self,
        surface: &TextSurface,
        raster_style: &TextSurfaceRasterStyle,
        render: &RenderContext,
        refresh_error: &mut Option<EguiTextSurfaceError>,
    ) -> Option<crate::text_surface::TextSurfaceLayout> {
        match self.raster(
            surface,
            raster_style,
            render.content_width,
            render.scale_factor,
        ) {
            Ok(frame) => Some(layout_for_surface(
                &frame,
                surface,
                layout_origin(surface, render.viewport_bounds),
            )),
            Err(error) => {
                *refresh_error = Some(error);
                None
            }
        }
    }
}
