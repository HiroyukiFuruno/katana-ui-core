use super::{StoryExample, StorybookOperationSequences};

use crate::DEFAULT_STORYBOOK_PAGE;

use crate::panel::StorybookPanel;

use katana_ui_core::interaction::UiCallbackLog;

use katana_ui_core::render_model::{UiNode, UiNodeKind};

use katana_ui_core::theme::ThemeSnapshot;

use serde::{Deserialize, Serialize};

#[path = "panel_interaction/legacy_detail.rs"]
mod legacy_detail;

#[path = "panel_interaction/legacy_dod.rs"]
mod legacy_dod;

#[path = "panel_interaction/legacy_dod_options.rs"]
mod legacy_dod_options;

#[path = "panel_interaction/legacy_dod_specs.rs"]
mod legacy_dod_specs;

pub use legacy_detail::StoryDetailContent;

pub(crate) use legacy_dod::LegacyDodReports;

pub use legacy_dod::{LegacyUiMarkerReport, PresetDifferenceReport, SettingsMutationReport};

const NAVIGATION_LABEL: &str = "Navigation";

const PREVIEW_LABEL: &str = "Preview";

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorybookPanelInteractionReport {
    pub story_selection: StorySelectionReport,
    pub theme_switch: ThemeSwitchReport,
    pub operation_sequence: Vec<OperationStepReport>,
    pub selector_operations: Vec<OperationStepReport>,
    pub overlay_dismissals: Vec<OperationStepReport>,
    pub color_picker_updates: Vec<OperationStepReport>,
    pub settings_mutations: Vec<SettingsMutationReport>,
    pub legacy_ui_markers: Vec<LegacyUiMarkerReport>,
    pub preset_differences: Vec<PresetDifferenceReport>,
    pub tree_view_option_mutations: Vec<OperationStepReport>,
    pub callback_log: Vec<CallbackLogReport>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorySelectionReport {
    pub selected_page: String,
    pub preview_page: String,
    pub navigation_items: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeSwitchReport {
    pub before_theme_id: String,
    pub after_theme_id: String,
    pub theme_control: bool,
    pub root_theme_id: String,
    pub navigation_theme_id: String,
    pub preview_theme_id: String,
    pub story_root_theme_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OperationStepReport {
    pub action: String,
    pub target_state_id: String,
    pub before_summary: String,
    pub after_summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CallbackLogReport {
    pub action: String,
    pub target_state_id: String,
    pub before_summary: String,
    pub after_summary: String,
}

#[path = "panel_interaction/panel_story_report.rs"]
mod panel_story_report;

#[cfg(test)]
use panel_story_report::{selected_story, story_child};
