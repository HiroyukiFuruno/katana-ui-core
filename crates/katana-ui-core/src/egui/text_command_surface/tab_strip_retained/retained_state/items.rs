use super::super::{
    TAB_GAP_PX, TabStripIcon, TabStripIconControl, TabStripPaintOperation, TabStripProjection,
    TabStripRetainedError, TabStripRetainedState, TabStripRootItem,
};
impl TabStripRetainedState {
    pub(in super::super) fn render_scrolled_items(
        &mut self,
        ui: &mut egui::Ui,
        projection: &TabStripProjection,
        tab_bounds: egui::Rect,
        horizontal_scroll_offset: f32,
        operations: &mut Vec<TabStripPaintOperation>,
        active_reveal_pending: &mut bool,
    ) -> Result<f32, TabStripRetainedError> {
        let mut item_result = Ok(());
        let mut next_horizontal_scroll_offset = horizontal_scroll_offset;
        ui.scope_builder(egui::UiBuilder::new().max_rect(tab_bounds), |tabs_ui| {
            let scroll_output = egui::ScrollArea::horizontal()
                .id_salt("root-tab-strip-scroll")
                .horizontal_scroll_offset(horizontal_scroll_offset)
                .max_width(tab_bounds.width())
                .max_height(tab_bounds.height())
                .auto_shrink([false, true])
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                .show(tabs_ui, |tabs_ui| {
                    let content_bounds = egui::Rect::from_min_size(
                        egui::pos2(
                            tab_bounds.min.x - horizontal_scroll_offset,
                            tab_bounds.min.y,
                        ),
                        tab_bounds.size(),
                    );
                    let x = self.render_projected_items(
                        tabs_ui,
                        projection,
                        content_bounds,
                        tab_bounds,
                        operations,
                        active_reveal_pending,
                    )?;
                    tabs_ui.allocate_rect(
                        egui::Rect::from_min_max(
                            content_bounds.min,
                            egui::pos2(x.max(content_bounds.max.x), content_bounds.max.y),
                        ),
                        egui::Sense::hover(),
                    );
                    Ok(())
                });
            self.tab_viewport = Some(scroll_output.inner_rect.intersect(tabs_ui.clip_rect()));
            next_horizontal_scroll_offset = scroll_output.state.clamped_offset().x;
            item_result = scroll_output.inner;
        });
        item_result?;
        Ok(next_horizontal_scroll_offset)
    }
    fn render_projected_items(
        &mut self,
        ui: &mut egui::Ui,
        projection: &TabStripProjection,
        content_bounds: egui::Rect,
        tab_bounds: egui::Rect,
        operations: &mut Vec<TabStripPaintOperation>,
        active_reveal_pending: &mut bool,
    ) -> Result<f32, TabStripRetainedError> {
        let mut x = content_bounds.min.x + TAB_GAP_PX;
        let mut tab_occurrence = 0;
        let mut group_occurrence = 0;
        for item in &projection.root_items {
            match item {
                TabStripRootItem::Tab(index) => {
                    if let Some(tab) = projection.tabs.get(*index) {
                        self.render_tab(
                            ui,
                            tab,
                            format!("root-tab-{tab_occurrence}"),
                            &mut x,
                            tab_bounds,
                            operations,
                            active_reveal_pending,
                        )?;
                    }
                    tab_occurrence += 1;
                }
                TabStripRootItem::Group(index) => {
                    if let Some(group) = projection.groups.get(*index) {
                        self.render_group(
                            ui,
                            group,
                            format!("root-group-{group_occurrence}"),
                            &mut x,
                            tab_bounds,
                            operations,
                            active_reveal_pending,
                        )?;
                    }
                    group_occurrence += 1;
                }
            }
        }
        if projection.root_items.is_empty() {
            self.render_fallback_items(
                ui,
                projection,
                &mut x,
                tab_bounds,
                operations,
                active_reveal_pending,
            )?;
        }
        Ok(x)
    }
    fn render_fallback_items(
        &mut self,
        ui: &mut egui::Ui,
        projection: &TabStripProjection,
        x: &mut f32,
        tab_bounds: egui::Rect,
        operations: &mut Vec<TabStripPaintOperation>,
        active_reveal_pending: &mut bool,
    ) -> Result<(), TabStripRetainedError> {
        for (index, tab) in projection.tabs.iter().enumerate() {
            self.render_tab(
                ui,
                tab,
                format!("root-tab-{index}"),
                x,
                tab_bounds,
                operations,
                active_reveal_pending,
            )?;
        }
        for (index, group) in projection.groups.iter().enumerate() {
            self.render_group(
                ui,
                group,
                format!("root-group-{index}"),
                x,
                tab_bounds,
                operations,
                active_reveal_pending,
            )?;
        }
        Ok(())
    }
    pub(in super::super) fn render_navigation(
        &mut self,
        ui: &mut egui::Ui,
        projection: &TabStripProjection,
        tab_bounds: egui::Rect,
        bounds: egui::Rect,
        operations: &mut Vec<TabStripPaintOperation>,
    ) -> Result<(), TabStripRetainedError> {
        if let Some(navigation) = projection.navigation.as_ref() {
            let mut navigation_x = tab_bounds.max.x + TAB_GAP_PX;
            self.render_icon_control(
                ui,
                TabStripIconControl {
                    icon: TabStripIcon::Previous,
                    presentation: &navigation.previous,
                    enabled: projection.capabilities.previous_available,
                    path: "tab-strip-previous",
                },
                &mut navigation_x,
                bounds,
                operations,
            )?;
            self.render_icon_control(
                ui,
                TabStripIconControl {
                    icon: TabStripIcon::Next,
                    presentation: &navigation.next,
                    enabled: projection.capabilities.next_available,
                    path: "tab-strip-next",
                },
                &mut navigation_x,
                bounds,
                operations,
            )?;
        }
        Ok(())
    }
}
