use super::{
    AccessKitTargetClass, CommandChromePaintStyle, CommandChromeRasterStyle, GlobalActionRow,
    KucGlobalActionEvent, KucGlobalActionsProjection, KucGlobalActionsRenderer,
    LogicalRasterExtent, PADDING, PlatformTextRasterError, ROW_HEIGHT, TabStripPaintTexture,
    activated, paint_row,
};
use crate::egui::tab_strip_paint::TabStripPaintOperation;

pub(super) struct MenuFrame<'a> {
    pub(super) root: &'a str,
    pub(super) bounds: egui::Rect,
    pub(super) canvas: egui::Rect,
    pub(super) projection: &'a KucGlobalActionsProjection,
    pub(super) enabled: bool,
    pub(super) raster_style: &'a CommandChromeRasterStyle,
    pub(super) paint_style: &'a CommandChromePaintStyle,
}
impl KucGlobalActionsRenderer {
    pub(super) fn render_menu_trigger(
        &mut self,
        ui: &mut egui::Ui,
        frame: &MenuFrame<'_>,
        operations: &mut Vec<TabStripPaintOperation>,
    ) -> Result<(egui::Rect, f32), PlatformTextRasterError> {
        let root = frame.root;
        let bounds = frame.bounds;
        let canvas = frame.canvas;
        let projection = frame.projection;
        let enabled = frame.enabled;
        let raster_style = frame.raster_style;
        let paint_style = frame.paint_style;
        let trigger = self.raster(
            &projection.menu_label,
            ui.ctx().pixels_per_point(),
            raster_style,
        )?;
        let scale = ui.ctx().pixels_per_point();
        let trigger_width = LogicalRasterExtent::from_physical(trigger.width as usize, scale);
        let trigger_height = LogicalRasterExtent::from_physical(trigger.height as usize, scale);
        let width = (trigger_width as f32 + PADDING * 2.0).max(ROW_HEIGHT);
        let trigger_bounds = egui::Rect::from_min_size(bounds.min, egui::vec2(width, ROW_HEIGHT));
        let response = ui.interact(
            trigger_bounds,
            ui.scope_id().with(root).with("global-menu-trigger"),
            egui::Sense::click(),
        );
        if activated(ui, &response, enabled) {
            self.open = !self.open;
            ui.ctx().request_repaint();
        }
        paint_row(
            ui,
            &mut self.textures,
            operations,
            canvas,
            GlobalActionRow {
                rect: trigger_bounds,
                texture: trigger,
                logical_texture_size: egui::vec2(trigger_width as f32, trigger_height as f32),
                enabled,
                response_id: response.id,
                label: &projection.menu_label,
                identity: "kuc.global-menu",
                class: AccessKitTargetClass::GlobalActionMenu,
            },
            paint_style,
        );
        Ok((trigger_bounds, width))
    }
    pub(super) fn render_menu_entries(
        &mut self,
        ui: &mut egui::Ui,
        frame: &MenuFrame<'_>,
        clip: egui::Rect,
        width: f32,
        trigger_bounds: egui::Rect,
        operations: &mut Vec<TabStripPaintOperation>,
        events: &mut Vec<KucGlobalActionEvent>,
    ) -> Result<(), PlatformTextRasterError> {
        let root = frame.root;
        let bounds = frame.bounds;
        let (entries, entry_width) = self.measure_menu_entries(ui, frame, width)?;
        let menu_bounds = egui::Rect::from_min_size(
            egui::pos2(bounds.min.x, bounds.max.y),
            egui::vec2(entry_width, ROW_HEIGHT * entries.len() as f32),
        );
        let outside = ui.input(|input| input.events.iter().any(|event| matches!(event, egui::Event::PointerButton { pos, pressed: true, .. } if !trigger_bounds.contains(*pos) && !menu_bounds.contains(*pos))));
        if self.open && outside {
            self.open = false;
            ui.ctx().request_repaint();
        }
        {
            let area_id = ui.scope_id().with(root).with("global-menu-entries");
            crate::egui::measured_area::initialize(ui.ctx(), area_id, menu_bounds);
            egui::Area::new(area_id)
                .fixed_pos(menu_bounds.min)
                .interactable(self.open)
                .order(egui::Order::Foreground)
                .show(ui.ctx(), |child| {
                    child.set_clip_rect(child.clip_rect().intersect(clip));
                    child.set_min_size(menu_bounds.size());
                    if !self.open {
                        return;
                    }
                    self.render_action_rows(
                        child,
                        frame,
                        menu_bounds,
                        entry_width,
                        entries,
                        operations,
                        events,
                    );
                });
        }
        Ok(())
    }
    fn measure_menu_entries(
        &mut self,
        ui: &egui::Ui,
        frame: &MenuFrame<'_>,
        width: f32,
    ) -> Result<(Vec<(TabStripPaintTexture, egui::Vec2)>, f32), PlatformTextRasterError> {
        let projection = frame.projection;
        let raster_style = frame.raster_style;
        let scale = ui.ctx().pixels_per_point();

        let mut entries = Vec::with_capacity(projection.actions.len());
        let mut entry_width = width;
        for action in &projection.actions {
            let texture = self.raster(&action.label, ui.ctx().pixels_per_point(), raster_style)?;
            let logical_width = LogicalRasterExtent::from_physical(texture.width as usize, scale);
            let logical_height = LogicalRasterExtent::from_physical(texture.height as usize, scale);
            entry_width = entry_width.max(logical_width as f32 + PADDING * 2.0);
            entries.push((
                texture,
                egui::vec2(logical_width as f32, logical_height as f32),
            ));
        }
        Ok((entries, entry_width))
    }
    fn render_action_rows(
        &mut self,
        child: &mut egui::Ui,
        frame: &MenuFrame<'_>,
        menu_bounds: egui::Rect,
        entry_width: f32,
        entries: Vec<(TabStripPaintTexture, egui::Vec2)>,
        operations: &mut Vec<TabStripPaintOperation>,
        events: &mut Vec<KucGlobalActionEvent>,
    ) {
        for (index, (action, (texture, logical_texture_size))) in
            frame.projection.actions.iter().zip(entries).enumerate()
        {
            let rect = egui::Rect::from_min_size(
                egui::pos2(
                    menu_bounds.min.x,
                    menu_bounds.min.y + index as f32 * ROW_HEIGHT,
                ),
                egui::vec2(entry_width, ROW_HEIGHT),
            );
            let identity = action.target.identity();
            let response =
                child.interact(rect, child.scope_id().with(&identity), egui::Sense::click());
            child.allocate_rect(rect, egui::Sense::hover());
            if activated(child, &response, action.enabled) {
                events.push(KucGlobalActionEvent {
                    target: action.target.clone(),
                });
                self.open = false;
                child.ctx().request_repaint();
            }
            paint_row(
                child,
                &mut self.textures,
                operations,
                frame.canvas,
                GlobalActionRow {
                    rect,
                    texture,
                    logical_texture_size,
                    enabled: action.enabled,
                    response_id: response.id,
                    label: &action.label,
                    identity: &identity,
                    class: AccessKitTargetClass::GlobalAction,
                },
                frame.paint_style,
            );
        }
    }
}
