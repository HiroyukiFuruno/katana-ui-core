use super::super::types::EguiTextCommandSurfaceOutput;
use super::global_actions::KucGlobalActionEvent;
use super::{
    EguiTextCommandSurfaceRoot, EguiTextCommandSurfaceRootError, TextCommandSurfaceStyle,
    global_action_render,
};
use crate::egui::artifact_compositor::ArtifactPaintPlanRef;
use crate::egui::tab_strip_paint::TabStripPaintPlan;
use crate::egui::text_surface::TextSurfacePaintPlan;

const GLOBAL_MENU_HEIGHT_PX: f32 = 28.0;

pub(super) struct RootProjectionMounts {
    pub(super) breadcrumb_open: bool,
    pub(super) canvas: egui::Rect,
    pub(super) global: Option<egui::Rect>,
    pub(super) breadcrumb: Option<egui::Rect>,
    pub(super) dialog_open: bool,
}

pub(super) struct RootProjectionPlans {
    global: Option<TabStripPaintPlan>,
    preview: Option<TextSurfacePaintPlan>,
    breadcrumb: Option<TextSurfacePaintPlan>,
}
impl RootProjectionPlans {
    pub(super) fn append_to<'a>(&'a self, plans: &mut Vec<ArtifactPaintPlanRef<'a>>) {
        if let Some(plan) = &self.global {
            plans.push(ArtifactPaintPlanRef::TabStrip(plan));
        }
        if let Some(plan) = &self.preview {
            plans.push(ArtifactPaintPlanRef::TextSurface(plan));
        }
        if let Some(plan) = &self.breadcrumb {
            plans.push(ArtifactPaintPlanRef::TextSurface(plan));
        }
    }
}
impl EguiTextCommandSurfaceRoot {
    pub(super) fn allocate_projection_mounts(
        &self,
        ui: &mut egui::Ui,
        dialog_open: bool,
    ) -> RootProjectionMounts {
        let root_canvas = ui.available_rect_before_wrap();
        let global_bounds = self
            .global_actions
            .as_ref()
            .filter(|actions| actions.displays_menu())
            .map(|_| {
                ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), GLOBAL_MENU_HEIGHT_PX),
                    egui::Sense::hover(),
                )
                .0
            });
        let breadcrumb_bounds = self.breadcrumb.as_ref().map(|_| {
            ui.allocate_exact_size(
                egui::vec2(
                    ui.available_width(),
                    super::super::breadcrumb_render::BREADCRUMB_HEIGHT,
                ),
                egui::Sense::hover(),
            )
            .0
        });
        let breadcrumb_open = self
            .breadcrumb
            .as_ref()
            .is_some_and(|lease| !lease.open_path.is_empty());
        RootProjectionMounts {
            canvas: root_canvas,
            global: global_bounds,
            breadcrumb: breadcrumb_bounds,
            dialog_open,
            breadcrumb_open,
        }
    }

    pub(super) fn render_projections(
        &mut self,
        ui: &mut egui::Ui,
        style: &TextCommandSurfaceStyle,
        output: &mut EguiTextCommandSurfaceOutput,
        mounts: RootProjectionMounts,
        events: &mut Vec<KucGlobalActionEvent>,
    ) -> Result<RootProjectionPlans, EguiTextCommandSurfaceRootError> {
        let global = self.render_global_projection(ui, style, output, &mounts, events)?;
        let preview = ui
            .add_enabled_ui(!mounts.dialog_open, |ui| {
                self.render_preview_projection(ui, style, output)
            })
            .inner?;
        let breadcrumb = ui
            .add_enabled_ui(!mounts.dialog_open, |ui| {
                self.render_breadcrumb_projection(ui, style, output, &mounts)
            })
            .inner?;
        Ok(RootProjectionPlans {
            global,
            preview,
            breadcrumb,
        })
    }
    fn render_global_projection(
        &mut self,
        ui: &mut egui::Ui,
        style: &TextCommandSurfaceStyle,
        output: &mut EguiTextCommandSurfaceOutput,
        mounts: &RootProjectionMounts,
        events: &mut Vec<KucGlobalActionEvent>,
    ) -> Result<Option<TabStripPaintPlan>, EguiTextCommandSurfaceRootError> {
        let (Some(bounds), Some(actions)) = (mounts.global, self.global_actions.as_ref()) else {
            return Ok(None);
        };
        output.root_bounds = global_action_render::ui_rect(mounts.canvas);
        if mounts.dialog_open {
            self.global_renderer = None;
            return Ok(None);
        }
        let mut renderer = match self.global_renderer.take() {
            Some(renderer) => renderer,
            None => global_action_render::KucGlobalActionsRenderer::new(
                std::sync::Arc::clone(&self.adapter.catalog),
                self.adapter.text_raster_config.clone(),
            )
            .map_err(|error| {
                EguiTextCommandSurfaceRootError::GlobalActionRaster(error.to_string())
            })?,
        };
        let rendered = renderer.show(
            ui,
            &self.identity,
            bounds,
            mounts.canvas,
            actions,
            !mounts.dialog_open,
            &style.chrome_raster,
            &style.chrome_paint,
        );
        self.global_renderer = Some(renderer);
        let (produced, plan) = rendered.map_err(|error| {
            EguiTextCommandSurfaceRootError::GlobalActionRaster(error.to_string())
        })?;
        events.extend(produced);
        Ok(Some(plan))
    }
    fn render_preview_projection(
        &mut self,
        ui: &mut egui::Ui,
        style: &TextCommandSurfaceStyle,
        output: &mut EguiTextCommandSurfaceOutput,
    ) -> Result<Option<TextSurfacePaintPlan>, EguiTextCommandSurfaceRootError> {
        let (Some(preview), Some(controls)) = (
            output.preview.as_ref(),
            self.editor_viewport
                .as_mut()
                .and_then(|viewport| viewport.controls.as_mut()),
        ) else {
            return Ok(None);
        };
        let area = preview.paint_plan.surface_bounds;
        let bounds = egui::Rect::from_min_size(
            egui::pos2(area.x as f32, area.y as f32),
            egui::vec2(area.width as f32, area.height as f32),
        );
        let rendered = super::super::preview_controls_render::show(ui, bounds, controls, style)
            .map_err(EguiTextCommandSurfaceRootError::Serialization)?;
        output.navigation_submissions.extend(rendered.submissions);
        Ok(Some(rendered.plan))
    }
    fn render_breadcrumb_projection(
        &mut self,
        ui: &mut egui::Ui,
        style: &TextCommandSurfaceStyle,
        output: &mut EguiTextCommandSurfaceOutput,
        mounts: &RootProjectionMounts,
    ) -> Result<Option<TextSurfacePaintPlan>, EguiTextCommandSurfaceRootError> {
        let (Some(bounds), Some(lease)) = (mounts.breadcrumb, self.breadcrumb.as_mut()) else {
            return Ok(None);
        };
        let rendered = super::super::breadcrumb_render::show(ui, bounds, lease, style)
            .map_err(EguiTextCommandSurfaceRootError::Serialization)?;
        output.navigation_submissions.extend(rendered.submissions);
        output.root_bounds = global_action_render::ui_rect(mounts.canvas);
        Ok(Some(rendered.plan))
    }
}
