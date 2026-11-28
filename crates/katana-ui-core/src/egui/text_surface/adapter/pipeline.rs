use super::super::artifact_model::{EguiTextSurfaceError, EguiTextSurfaceOutput};
use super::super::events::OrderedKeyboardInput;
use super::super::model::{
    EguiTextSurfaceAdapter, EguiTextSurfaceInputPolicy, TextSurfacePaintStyle,
    TextSurfaceRasterStyle,
};
use super::super::raster::RasterFrame;
use crate::render_model::UiRect;
use crate::text_surface::{TextSurface, TextSurfaceFrameRecord, TextSurfaceLayout};

mod after_input;
mod before_input;
mod dispatch;
mod output;

pub(super) struct RenderContext {
    surface_width: f32,
    scale_factor: f32,
    gutter_width: u32,
    content_width: f32,
    response: egui::Response,
    surface_bounds: UiRect,
    viewport_bounds: UiRect,
    raster_frame: RasterFrame,
    layout: TextSurfaceLayout,
    frame: TextSurfaceFrameRecord,
    pointer_exclusion_bounds: Vec<UiRect>,
    pending_focus_request: Option<bool>,
}

impl EguiTextSurfaceAdapter {
    pub(crate) fn show_with_ordered_input_unpainted(
        &mut self,
        ui: &mut egui::Ui,
        surface: &mut TextSurface,
        raster_style: &TextSurfaceRasterStyle,
        paint_style: &TextSurfacePaintStyle,
        input_policy: &EguiTextSurfaceInputPolicy,
        ordered: Option<&mut dyn OrderedKeyboardInput>,
    ) -> Result<EguiTextSurfaceOutput, EguiTextSurfaceError> {
        let mut render = RenderContext::before_input(self, ui, surface, raster_style)?;
        let mut events = self.take_discard_replay_events(ui.ctx(), render.response.id);
        events.extend(self.dispatch_input(
            ui,
            surface,
            raster_style,
            input_policy,
            ordered,
            &render,
        )?);
        let focus_request = self.synchronize_focus(ui, surface, &render.response);
        let scroll_request = render.refresh_after_input(self, surface, raster_style)?;
        render.append_controlled_events(
            &mut events,
            scroll_request.as_ref(),
            focus_request.as_ref(),
        );
        self.finish_output(
            ui,
            surface,
            raster_style,
            paint_style,
            input_policy,
            OutputState::new(render, events, scroll_request, focus_request),
        )
    }
}

pub(super) struct OutputState {
    pub(super) render: RenderContext,
    pub(super) events: Vec<crate::text_surface::TextSurfaceEvent>,
    pub(super) scroll_request: Option<crate::text_surface::TextSurfaceScrollRequestResult>,
    pub(super) focus_request: Option<crate::text_surface::TextSurfaceFocusRequestResult>,
}

impl OutputState {
    fn new(
        render: RenderContext,
        events: Vec<crate::text_surface::TextSurfaceEvent>,
        scroll_request: Option<crate::text_surface::TextSurfaceScrollRequestResult>,
        focus_request: Option<crate::text_surface::TextSurfaceFocusRequestResult>,
    ) -> Self {
        Self {
            render,
            events,
            scroll_request,
            focus_request,
        }
    }
}
