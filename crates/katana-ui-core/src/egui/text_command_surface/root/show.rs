use super::{
    EguiTextCommandSurfaceRoot, EguiTextCommandSurfaceRootError, EguiTextCommandSurfaceRootOutput,
    TextCommandSurfaceStyle,
};

impl EguiTextCommandSurfaceRoot {
    /// Renders one actual root frame and returns only its closed frame/event contracts.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        style: &TextCommandSurfaceStyle,
    ) -> Result<EguiTextCommandSurfaceRootOutput, EguiTextCommandSurfaceRootError> {
        let (dialog_open, history_frame) = self.begin_root_frame(ui)?;
        let mounts = self.allocate_projection_mounts(ui, dialog_open);
        let replay =
            super::global_discard_replay::GlobalDiscardReplay::new(ui.ctx(), &self.identity);
        let mut global_events = replay.take_replay(ui.ctx());
        let replayed_navigation = self.navigation_discard_replay.take_replay(ui.ctx());
        let global_menu_open =
            self.collect_global_input(ui, &mut global_events, mounts.global.is_some());
        let blocked = dialog_open || global_menu_open || mounts.breadcrumb_open;
        let mut output = self.render_blocked_children(ui, style, blocked, history_frame)?;
        let projections =
            self.render_projections(ui, style, &mut output, mounts, &mut global_events)?;
        let current_navigation = std::mem::take(&mut output.navigation_submissions);
        let navigation_submissions =
            super::navigation_discard_replay::NavigationDiscardReplay::merge_current_pass(
                replayed_navigation,
                current_navigation,
            );
        self.navigation_discard_replay
            .record_current_pass(ui.ctx(), navigation_submissions.clone());
        output.navigation_submissions = navigation_submissions;
        replay.record_current_pass(ui.ctx(), global_events.clone());
        self.finish_frame(ui, output, global_events, projections)
    }
}

#[cfg(test)]
#[path = "show_error_tests.rs"]
mod tests;
