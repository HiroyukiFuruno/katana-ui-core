include!("declarations_core_button.rs");
include!("declarations_core_canvas.rs");
include!("declarations_core_command_chrome.rs");
include!("declarations_core_context.rs");
include!("declarations_core_coverage.rs");
include!("declarations_core_dedicated.rs");
include!("declarations_core_inspector.rs");
include!("declarations_core_interaction.rs");
include!("declarations_core_layout.rs");
include!("declarations_core_legacy.rs");
include!("declarations_core_list.rs");
include!("declarations_core_live.rs");
include!("declarations_core_modal.rs");
include!("declarations_core_navigation.rs");
include!("declarations_core_palette.rs");
include!("declarations_core_panel.rs");
include!("declarations_core_presentation.rs");
include!("declarations_core_preset.rs");
include!("declarations_core_preview.rs");
include!("declarations_core_render.rs");
include!("declarations_core_runtime.rs");
include!("declarations_core_screen_state.rs");
include!("declarations_interaction_choice.rs");
include!("declarations_interaction_form.rs");
include!("declarations_interaction_layout.rs");
include!("declarations_interaction_menu.rs");
include!("declarations_interaction_progress.rs");
include!("declarations_interaction_selection.rs");
include!("declarations_interaction_surface.rs");
include!("declarations_interaction_tabs.rs");
include!("declarations_interaction_text.rs");
include!("declarations_state_interaction.rs");
include!("declarations_state_screen_state.rs");
include!("declarations_state_scrollbar.rs");
include!("declarations_state_search.rs");
include!("declarations_state_selection.rs");
include!("declarations_state_shell.rs");
include!("declarations_state_storybook.rs");
include!("declarations_state_switch.rs");
include!("declarations_state_text.rs");
include!("declarations_state_tree.rs");
include!("declarations_state_types.rs");
include!("declarations_state_visual.rs");

#[cfg(test)]
mod visual_interaction_closeable_tab_strip_context_support;

#[cfg(test)]
mod visual_interaction_closeable_tab_strip_context_tests;

pub use canvas::Canvas;

pub use coverage::StorybookVisualCoverageReport;

pub use live_interaction_audit::StorybookLiveInteractionAuditReport;

pub use presentation::StorybookPresentation;

pub use runtime::{
    StorybookDependencyRuntimeReport, StorybookKeyboardRuntimeReport,
    StorybookMouseTraceRuntimeReport, StorybookRuntimeReport, StorybookVisualError,
    StorybookWindowRun,
};

use std::path::Path;

pub use text::TextRenderer;

pub use text_command_root_storybook::FullRootArtifactError;

pub use text_selection::SelectableTextRun;

pub use text_surface_script_types::TextSurfaceArtifactError;

pub use types::StorybookVisual;

pub use ui_tree_canvas::UiTreeCanvasRenderer;

pub use ui_tree_canvas_types::{
    CanvasBlitRequest, RgbaBlitRequest, UiTreeHitRect, UiTreeHostActionHit,
    UiTreeHostActionHitQuery, UiTreeInteractionTarget, UiTreeNodeHit, UiTreeRenderArea,
};

pub use ui_tree_interaction_surface::UiTreeInteractionSurface;

pub use ui_tree_storybook_host::UiTreeStorybookHost;

pub use ui_tree_surface_host::UiTreeSurfaceHost;

#[path = "visual_model/preset_clicked_png.rs"]
mod preset_clicked_png;

#[path = "visual_model/report_render_png.rs"]
mod report_render_png;
