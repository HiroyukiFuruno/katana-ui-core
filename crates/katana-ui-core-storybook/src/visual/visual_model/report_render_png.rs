use super::{
    Canvas, FullRootArtifactError, Path, StorybookDependencyRuntimeReport,
    StorybookKeyboardRuntimeReport, StorybookLiveInteractionAuditReport,
    StorybookMouseTraceRuntimeReport, StorybookVisual, StorybookVisualCoverageReport,
    TextSurfaceArtifactError, command_chrome_artifact_writer, command_chrome_script_types,
    coverage, live_interaction_audit, modal, navigation_tree, panel_scroll_state,
    preset_tab_scroll, render, runtime_dependency, screen_state, text_command_root_storybook,
    text_surface_artifact_writer, window_interaction, window_keyboard, window_mouse_trace,
};

impl StorybookVisual {
    pub fn write_text_command_root_artifact(
        output_dir: &std::path::Path,
    ) -> Result<(), FullRootArtifactError> {
        text_command_root_storybook::write_artifact(output_dir)
    }

    pub fn write_text_surface_artifact(
        output_dir: &std::path::Path,
    ) -> Result<(), TextSurfaceArtifactError> {
        text_surface_artifact_writer::write_scripted_artifact(output_dir)
    }

    pub fn write_command_chrome_artifact(
        output_dir: &std::path::Path,
    ) -> Result<(), command_chrome_script_types::CommandChromeArtifactError> {
        command_chrome_artifact_writer::write_scripted_artifact(output_dir)
    }
}

impl StorybookVisual {
    #[must_use]
    pub fn dependency_runtime_report(self) -> StorybookDependencyRuntimeReport {
        runtime_dependency::runtime_report()
    }

    #[must_use]
    pub fn keyboard_runtime_report(self) -> StorybookKeyboardRuntimeReport {
        window_keyboard::runtime_report()
    }

    #[must_use]
    pub fn mouse_trace_runtime_report(self) -> StorybookMouseTraceRuntimeReport {
        window_mouse_trace::runtime_report()
    }

    #[must_use]
    pub fn render(self) -> Canvas {
        render::render_storybook_canvas()
    }

    pub fn save_png(self, path: &Path) -> image::ImageResult<()> {
        self.render().save_png(path)
    }

    #[must_use]
    pub fn render_scenario(self, theme_id: &str, selected_page: &str, operation: bool) -> Canvas {
        render::render_storybook_canvas_for(theme_id, selected_page, operation)
    }

    pub fn save_scenario_png(
        self,
        path: &Path,
        theme_id: &str,
        selected_page: &str,
        operation: bool,
    ) -> image::ImageResult<()> {
        self.render_scenario(theme_id, selected_page, operation)
            .save_png(path)
    }

    pub fn save_preset_scrolled_png(
        self,
        path: &Path,
        theme_id: &str,
        selected_page: &str,
        preset_index: usize,
        scroll_y: usize,
    ) -> image::ImageResult<()> {
        self.render_preset(theme_id, selected_page, preset_index, scroll_y)
            .save_png(path)
    }

    pub fn save_preset_scrolled_png_with_scrollbar(
        self,
        path: &Path,
        theme_id: &str,
        selected_page: &str,
        preset_index: usize,
        scroll_y: usize,
        scrollbar_visible: bool,
    ) -> image::ImageResult<()> {
        self.render_preset_with_scrollbar(
            theme_id,
            selected_page,
            preset_index,
            scroll_y,
            scrollbar_visible,
        )
        .save_png(path)
    }

    #[must_use]
    pub fn render_scrolled(
        self,
        theme_id: &str,
        selected_page: &str,
        operation: bool,
        scroll_y: usize,
    ) -> Canvas {
        render::render_storybook_canvas_scrolled(theme_id, selected_page, operation, scroll_y)
    }

    #[must_use]
    pub fn render_preset(
        self,
        theme_id: &str,
        selected_page: &str,
        preset_index: usize,
        scroll_y: usize,
    ) -> Canvas {
        render::render_storybook_canvas_for_preset(theme_id, selected_page, preset_index, scroll_y)
    }

    #[must_use]
    pub fn render_preset_with_scrollbar(
        self,
        theme_id: &str,
        selected_page: &str,
        preset_index: usize,
        scroll_y: usize,
        scrollbar_visible: bool,
    ) -> Canvas {
        render::render_storybook_canvas_with_options(render::StorybookRenderOptions {
            theme_id,
            selected_page,
            selected_instance_id: window_interaction::DEFAULT_INSTANCE_ID,
            preset_index,
            preset_tab_scroll_x: preset_tab_scroll::active_index_scroll_x(
                selected_page,
                preset_index,
            ),
            scroll_y,
            scrollbar_visible,
            panel_scroll: panel_scroll_state::PanelScrollOffsets::default(),
            tree_expansion: navigation_tree::TreeExpansionState::default(),
            show_navigation_lines: true,
            show_navigation_text_connectors: false,
            screen_state: screen_state::StorybookScreenState::default(),
        })
    }

    pub fn save_modal_png(self, path: &Path) -> image::ImageResult<()> {
        modal::render_modal_canvas().save_png(path)
    }

    #[must_use]
    pub fn coverage_report(self) -> StorybookVisualCoverageReport {
        let examples = crate::StoryCatalog.examples();
        coverage::visual_coverage_report(&examples)
    }

    #[must_use]
    pub fn live_interaction_audit_report(self) -> StorybookLiveInteractionAuditReport {
        live_interaction_audit::live_interaction_audit_report()
    }
}
