use super::{
    ContextMenuAction, ContextMenuAdapterError, ContextMenuEvent, EguiContextMenuAdapter,
    EguiContextMenuFrameRecord, EguiContextMenuOutput, MenuAreaOutput,
    TextSurfaceContextTargetAnchor, artifact_frame, egui_rect, keyboard_actions, menu_items,
    paint_plan, publish_menu, translate_plan,
};

impl EguiContextMenuAdapter {
    pub(super) fn apply_keyboard_actions(
        &mut self,
        ui: &egui::Ui,
        items: &[super::super::types::ContextMenuPresentationItem],
        bounds: crate::render_model::UiRect,
        height: u32,
    ) -> Vec<ContextMenuEvent> {
        let keyboard = ui.input(|input| {
            keyboard_actions(
                input,
                items,
                &mut self.submenu_path,
                self.menu.current_highlighted_path(),
                &mut self.type_ahead,
            )
        });
        let changed = keyboard
            .iter()
            .any(|action| matches!(action, ContextMenuAction::Highlight { .. }));
        let events = self.apply_actions(keyboard);
        if changed {
            self.reveal_keyboard_highlight(bounds, height, items.len());
        }
        events
    }

    pub(super) fn show_menu_area(
        &self,
        ui: &mut egui::Ui,
        bounds: crate::render_model::UiRect,
        items: &[super::super::types::ContextMenuPresentationItem],
    ) -> (egui::Response, MenuAreaOutput) {
        let area_id = ui.scope_id().with("kuc-context-menu-surface");
        let parent_enabled = ui.is_enabled();
        crate::egui::measured_area::initialize(ui.ctx(), area_id, egui_rect(bounds));
        let area = egui::Area::new(area_id)
            .order(egui::Order::Foreground)
            .constrain(false)
            .fixed_pos(egui::pos2(bounds.x as f32, bounds.y as f32))
            .enabled(parent_enabled)
            .show(ui.ctx(), |menu_ui| {
                menu_ui.set_min_size(egui::vec2(bounds.width as f32, bounds.height as f32));
                menu_ui.set_clip_rect(egui_rect(bounds));
                publish_menu(menu_ui, area_id, bounds);
                egui::ScrollArea::vertical()
                    .id_salt(area_id.with(("overflow-clip", &self.submenu_path)))
                    .scroll_source(egui::scroll_area::ScrollSource::NONE)
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .auto_shrink([false, false])
                    .max_width(bounds.width as f32)
                    .max_height(bounds.height as f32)
                    .content_margin(egui::Margin::ZERO)
                    .vertical_scroll_offset(0.0)
                    .show(menu_ui, |scroll_ui| {
                        scroll_ui.set_clip_rect(egui_rect(bounds));
                        menu_items(
                            scroll_ui,
                            area_id,
                            bounds,
                            items,
                            &self.submenu_path,
                            self.vertical_scroll_offset,
                        )
                    })
                    .inner
            });
        (area.response, area.inner)
    }

    pub(super) fn finish_open(
        &mut self,
        ui: &mut egui::Ui,
        measured: super::super::paint::ContextMenuMeasuredPlan,
        bounds: crate::render_model::UiRect,
        anchor: TextSurfaceContextTargetAnchor,
        item_frames: Vec<super::super::types::EguiContextMenuItemFrame>,
        focused: bool,
        events: Vec<ContextMenuEvent>,
    ) -> Result<EguiContextMenuOutput, ContextMenuAdapterError> {
        let plan = translate_plan(&measured, bounds, self.vertical_scroll_offset);
        paint_plan(ui, &mut self.textures, &plan);
        self.last_successful_bounds = Some(bounds);
        let record = EguiContextMenuFrameRecord {
            bounds,
            viewport_bounds: anchor.viewport_bounds(),
            highlighted_path: self.menu.current_highlighted_path().to_vec(),
            focused,
            items: item_frames,
        };
        let artifact = artifact_frame(record.clone(), plan, events.clone())?;
        Ok(EguiContextMenuOutput {
            record: Some(record),
            events,
            artifact: Some(artifact),
        })
    }
}
