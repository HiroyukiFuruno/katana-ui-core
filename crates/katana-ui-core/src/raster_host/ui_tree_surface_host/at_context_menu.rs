use super::{
    Canvas, UiGridCellAppearance, UiNode, UiTreeInteractionTarget, UiTreeRenderArea,
    UiTreeStorybookHost, UiTreeSurfaceHost,
};

impl UiTreeSurfaceHost {
    /// Measures cell text using the same settings as rendering, before clipping.
    #[must_use]
    pub fn grid_cell_line_count(
        &self,
        text: &str,
        appearance: &UiGridCellAppearance,
        outer_width: usize,
    ) -> usize {
        self.host
            .grid_cell_line_count(text, appearance, outer_width)
    }

    pub fn render(&self, canvas: &mut Canvas, root: &UiNode, area: UiTreeRenderArea) {
        self.host.render(canvas, root, area);
    }

    #[must_use]
    pub fn interaction_target_at(
        &self,
        root: &UiNode,
        area: UiTreeRenderArea,
        x: f32,
        y: f32,
    ) -> Option<UiTreeInteractionTarget> {
        self.host.interaction_target_at(root, area, x, y)
    }

    #[must_use]
    pub fn context_menu_host_action_at(
        root: &UiNode,
        x: f32,
        y: f32,
    ) -> Option<katana_ui_core::render_model::UiHostActionPlan> {
        UiTreeStorybookHost::context_menu_host_action_at(root, x, y)
    }

    #[must_use]
    pub fn context_menu_item_center_for_id(root: &UiNode, item_id: &str) -> Option<(f32, f32)> {
        UiTreeStorybookHost::context_menu_item_center_for_id(root, item_id)
    }
}
