use super::{
    EguiTextSurfaceAdapter, EguiTextSurfaceFrameRecord, PaintLayers, RenderContext, TextSurface,
    TextSurfaceEvent, TextSurfaceFocusRequestResult, TextSurfaceScrollRequestResult,
    context_target_from_actual_input, focus_request_event, placeholder_bounds,
    raster_texture_bounds, scroll_request_event,
};

impl EguiTextSurfaceAdapter {
    pub(super) fn context_target(
        ui: &egui::Ui,
        surface: &mut TextSurface,
        render: &RenderContext,
        record: &EguiTextSurfaceFrameRecord,
        events: &mut Vec<TextSurfaceEvent>,
    ) -> Option<super::super::super::super::artifact_model::TextSurfaceContextTargetAnchor> {
        let (target, pointer_context_invoked) =
            context_target_from_actual_input(ui, &render.response, record);
        if target.is_some() && !pointer_context_invoked {
            events.extend(
                surface
                    .apply_action(
                        crate::text_surface::TextSurfaceAction::RequestContextTarget {
                            selection: record.frame.selection.range,
                        },
                    )
                    .events,
            );
        }
        target
    }
}

impl RenderContext {
    pub(super) fn record(
        &self,
        surface: &TextSurface,
        placeholder: Option<&super::super::super::super::raster::RasterFrame>,
        scroll_request: Option<TextSurfaceScrollRequestResult>,
        focus_request: Option<TextSurfaceFocusRequestResult>,
    ) -> EguiTextSurfaceFrameRecord {
        EguiTextSurfaceFrameRecord {
            texture_bounds: raster_texture_bounds(
                &self.frame.content_bounds,
                &self.raster_frame,
                self.scale_factor,
            ),
            hit_target: surface.state().text_area.state_id.as_str().to_string(),
            raster_identity: self.raster_frame.identity.clone(),
            placeholder_raster_identity: placeholder.map(|value| value.identity.clone()),
            placeholder_texture_bounds: placeholder_bounds(
                &self.frame.content_bounds,
                placeholder,
                self.scale_factor,
            ),
            layers: PaintLayers::build(placeholder.is_some()),
            scroll_request,
            focus_request,
            frame: self.frame.clone(),
        }
    }

    pub(in super::super) fn append_controlled_events(
        &self,
        events: &mut Vec<TextSurfaceEvent>,
        scroll_request: Option<&TextSurfaceScrollRequestResult>,
        focus_request: Option<&TextSurfaceFocusRequestResult>,
    ) {
        if let Some(result) = scroll_request {
            events.push(scroll_request_event(result));
        }
        if let Some(result) = focus_request {
            events.push(focus_request_event(result));
        }
    }
}
