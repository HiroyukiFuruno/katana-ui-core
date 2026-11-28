use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorybookVisualCoverageReport {
    pub required_ui: usize,
    pub dedicated_ui: usize,
    pub required_ui_fallbacks: usize,
    pub initial_visible_fallbacks: usize,
    pub modal_required: bool,
    pub non_empty_pixels: usize,
    pub theme_difference_pixels: usize,
    pub operation_difference_pixels: usize,
    pub selected_preview_visible: bool,
    pub selected_preview_interaction_visible: bool,
    pub detail_tables_hidden: bool,
    pub scrollbar_thumb_bottom: bool,
    pub contract_rows_fit: bool,
    pub inspector_rows_fit: bool,
    pub tree_view_selected: bool,
    pub tree_view_settings_visible: bool,
    pub tree_view_line_option_visible: bool,
    pub tree_view_node_marker_option_visible: bool,
    pub tree_view_trigger_option_visible: bool,
    pub tree_view_action_logged: bool,
    pub panel_scrollbars_visible: bool,
    pub navigation_collapsed_pixels_changed: usize,
    pub legacy_preview_signatures: usize,
    pub legacy_preview_signature_collisions: usize,
    pub missing_pages: Vec<String>,
}

impl StorybookVisualCoverageReport {
    #[must_use]
    pub fn summary(&self) -> String {
        format!(
            "required_ui={} dedicated_ui={} required_ui_fallbacks={} initial_visible_fallbacks={} modal_required={} non_empty_pixels={} theme_difference_pixels={} operation_difference_pixels={} selected_preview_visible={} selected_preview_interaction_visible={} detail_tables_hidden={} scrollbar_thumb_bottom={} contract_rows_fit={} inspector_rows_fit={} tree_view_selected={} tree_view_settings_visible={} tree_view_line_option_visible={} tree_view_node_marker_option_visible={} tree_view_trigger_option_visible={} tree_view_action_logged={} panel_scrollbars_visible={} navigation_collapsed_pixels_changed={} legacy_preview_signatures={} legacy_preview_signature_collisions={}",
            self.required_ui,
            self.dedicated_ui,
            self.required_ui_fallbacks,
            self.initial_visible_fallbacks,
            self.modal_required,
            self.non_empty_pixels,
            self.theme_difference_pixels,
            self.operation_difference_pixels,
            self.selected_preview_visible,
            self.selected_preview_interaction_visible,
            self.detail_tables_hidden,
            self.scrollbar_thumb_bottom,
            self.contract_rows_fit,
            self.inspector_rows_fit,
            self.tree_view_selected,
            self.tree_view_settings_visible,
            self.tree_view_line_option_visible,
            self.tree_view_node_marker_option_visible,
            self.tree_view_trigger_option_visible,
            self.tree_view_action_logged,
            self.panel_scrollbars_visible,
            self.navigation_collapsed_pixels_changed,
            self.legacy_preview_signatures,
            self.legacy_preview_signature_collisions,
        )
    }
}
