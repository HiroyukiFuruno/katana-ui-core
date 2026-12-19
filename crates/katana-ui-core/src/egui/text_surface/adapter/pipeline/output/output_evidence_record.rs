use super::{
    EguiTextSurfaceAdapter, EguiTextSurfaceError, EguiTextSurfaceFrameRecord,
    EguiTextSurfaceInputPolicy, EguiTextSurfaceOutput, OutputState, RenderContext, TextSurface,
    TextSurfaceArtifactFrame, TextSurfaceFocusRequestResult, TextSurfacePaintStyle,
    TextSurfaceRasterStyle, build_paint_plan, placeholder_raster_identity, publish_accesskit,
    publish_ime_output, rasterize_placeholder, synchronize_focus_request, ui_rect,
};

impl EguiTextSurfaceAdapter {
    pub(in super::super) fn synchronize_focus(
        &mut self,
        ui: &egui::Ui,
        surface: &mut TextSurface,
        response: &egui::Response,
    ) -> Option<TextSurfaceFocusRequestResult> {
        let request = (!ui.is_sizing_pass())
            .then(|| synchronize_focus_request(response, surface))
            .flatten();
        if let Some(TextSurfaceFocusRequestResult::Acknowledged(value)) = request.as_ref() {
            self.pending_focus_request = Some(value.focused);
        }
        request
    }

    pub(in super::super) fn finish_output(
        &mut self,
        ui: &mut egui::Ui,
        surface: &mut TextSurface,
        raster_style: &TextSurfaceRasterStyle,
        paint_style: &TextSurfacePaintStyle,
        input_policy: &EguiTextSurfaceInputPolicy,
        output: OutputState,
    ) -> Result<EguiTextSurfaceOutput, EguiTextSurfaceError> {
        let OutputState {
            render,
            mut events,
            scroll_request,
            focus_request,
        } = output;
        let placeholder = self.placeholder(surface, raster_style, &render)?;
        let record = render.record(surface, placeholder.as_ref(), scroll_request, focus_request);
        let paint_plan = self.paint_plan(
            &render,
            placeholder.as_ref(),
            &record,
            paint_style,
            raster_style,
        )?;
        self.publish_output(ui, surface, input_policy, &render, &record);
        let context_target = Self::context_target(ui, surface, &render, &record, &mut events);
        self.record_current_pass_events(ui.ctx(), render.response.id, events.clone());
        let artifact = TextSurfaceArtifactFrame::new(record.clone(), paint_plan, events.clone())?;
        Ok(EguiTextSurfaceOutput {
            record,
            events,
            artifact,
            context_target,
            raster: render.raster_frame.raster,
        })
    }

    pub(super) fn placeholder(
        &mut self,
        surface: &TextSurface,
        raster_style: &TextSurfaceRasterStyle,
        render: &RenderContext,
    ) -> Result<Option<super::super::super::super::raster::RasterFrame>, EguiTextSurfaceError> {
        rasterize_placeholder(
            &mut self.rasterizer,
            surface,
            raster_style,
            render.content_width,
            render.scale_factor,
            placeholder_raster_identity(surface, raster_style),
            &self.metrics,
        )
    }

    pub(super) fn paint_plan(
        &mut self,
        render: &RenderContext,
        placeholder: Option<&super::super::super::super::raster::RasterFrame>,
        record: &EguiTextSurfaceFrameRecord,
        paint_style: &TextSurfacePaintStyle,
        raster_style: &TextSurfaceRasterStyle,
    ) -> Result<crate::egui::text_surface::model::TextSurfacePaintPlan, EguiTextSurfaceError> {
        build_paint_plan(
            &mut self.rasterizer,
            &mut self.svg_rasterizer,
            &render.raster_frame,
            placeholder,
            record,
            paint_style,
            raster_style,
            render.scale_factor,
            &self.metrics,
        )
    }

    pub(super) fn publish_output(
        &self,
        ui: &mut egui::Ui,
        surface: &TextSurface,
        input_policy: &EguiTextSurfaceInputPolicy,
        render: &RenderContext,
        record: &EguiTextSurfaceFrameRecord,
    ) {
        publish_ime_output(ui, surface, record);
        let root_id = render.response.id;
        publish_accesskit(
            ui,
            root_id,
            record,
            &render.layout,
            surface.props().text_area.options().placeholder.as_str(),
            surface.props().text_area.options().max_rows == 1,
        );
        let bounds = ui_rect(render.response.rect);
        self.record_text_input_evidence(ui, surface, input_policy, record, root_id, bounds);
        self.record_context_target_evidence(ui, surface, input_policy, record, root_id, bounds);
    }

    pub(super) fn record_text_input_evidence(
        &self,
        ui: &egui::Ui,
        surface: &TextSurface,
        input_policy: &EguiTextSurfaceInputPolicy,
        record: &EguiTextSurfaceFrameRecord,
        root_id: egui::Id,
        bounds: crate::render_model::UiRect,
    ) {
        if input_policy.publish_text_input_target {
            crate::egui::text_command_surface::accesskit_evidence::record(ui.ctx(), crate::egui::text_command_surface::accesskit_evidence::AccessKitEvidence {
            response_id: root_id, bounds, label: surface.props().accessibility_label.clone(),
            disabled: record.frame.accessibility.root.disabled, target_identity: record.hit_target.clone(),
            target_class: crate::egui::text_command_surface::accesskit_evidence::AccessKitTargetClass::TextInput,
        });
        }
    }

    pub(super) fn record_context_target_evidence(
        &self,
        ui: &egui::Ui,
        surface: &TextSurface,
        input_policy: &EguiTextSurfaceInputPolicy,
        record: &EguiTextSurfaceFrameRecord,
        root_id: egui::Id,
        bounds: crate::render_model::UiRect,
    ) {
        if input_policy.publish_context_target {
            crate::egui::text_command_surface::accesskit_evidence::record(ui.ctx(), crate::egui::text_command_surface::accesskit_evidence::AccessKitEvidence {
            response_id: root_id, bounds, label: surface.props().accessibility_label.clone(),
            disabled: record.frame.accessibility.root.disabled, target_identity: "kuc.text-surface.context-target".to_owned(),
            target_class: crate::egui::text_command_surface::accesskit_evidence::AccessKitTargetClass::TextSurfaceContextTarget,
        });
        }
    }
}
