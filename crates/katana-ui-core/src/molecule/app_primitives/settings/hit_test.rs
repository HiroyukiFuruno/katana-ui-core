use super::{SettingsList, SettingsListAction, SettingsListLayoutMetrics};

use crate::render_model::UiCursor;

#[path = "hit_test_types.rs"]
mod hit_test_types;

pub use hit_test_types::{
    SettingsListHitRect, SettingsListHitTarget, SettingsListHitTestInput,
    SettingsListHitTestResult, SettingsListInteraction,
};

use hit_test_types::{action_for_result, hover_action_for_result};

struct SettingsHitRow {
    height: u32,
    result: SettingsListHitTestResult,
}

impl SettingsHitRow {
    const fn new(height: u32, result: SettingsListHitTestResult) -> Self {
        Self { height, result }
    }

    fn result_for_x(
        &self,
        _pointer_x: u32,
        _metrics: SettingsListLayoutMetrics,
    ) -> SettingsListHitTestResult {
        self.result.clone()
    }

    fn target(
        &self,
        list: &SettingsList,
        row_top: u32,
        viewport_width: u32,
        _metrics: SettingsListLayoutMetrics,
    ) -> Option<SettingsListHitTarget> {
        match &self.result {
            SettingsListHitTestResult::Field { field_id } => {
                let action = list.activation_action_for_field(field_id)?;
                Some(SettingsListHitTarget {
                    rect: SettingsListHitRect {
                        x: 0,
                        y: row_top,
                        width: viewport_width,
                        height: self.height,
                    },
                    result: self.result.clone(),
                    cursor: UiCursor::Pointer,
                    hover_node_id: Some(SettingsList::field_node_id(field_id)),
                    hover_action: hover_action_for_result(&self.result),
                    action: Some(action),
                })
            }
            SettingsListHitTestResult::ToggleSection { section_id } => {
                Some(SettingsListHitTarget {
                    rect: SettingsListHitRect {
                        x: 0,
                        y: row_top,
                        width: viewport_width,
                        height: self.height,
                    },
                    result: self.result.clone(),
                    cursor: UiCursor::Pointer,
                    hover_node_id: Some(SettingsList::section_node_id(section_id)),
                    hover_action: hover_action_for_result(&self.result),
                    action: action_for_result(&self.result),
                })
            }
            SettingsListHitTestResult::None => None,
        }
    }

    fn interaction(
        &self,
        list: &SettingsList,
        row_top: u32,
        pointer_x: u32,
        absolute_y: u32,
        viewport_width: u32,
        metrics: SettingsListLayoutMetrics,
    ) -> SettingsListInteraction {
        let result = self.result_for_x(pointer_x, metrics);
        let target = self
            .target(list, row_top, viewport_width, metrics)
            .filter(|target| target.rect.contains(pointer_x, absolute_y));
        SettingsListInteraction::from_result_and_target(result, target)
    }
}

#[path = "hit_test/hit_target_interaction.rs"]
mod hit_target_interaction;
pub(super) use hit_target_interaction::{
    action_for_hit, content_height, cursor_for_hit, hit_target_for_field, hit_target_for_hit,
    hit_target_for_section, hit_targets, hit_test, interaction_for_hit,
};
