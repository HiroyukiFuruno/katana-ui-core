use super::{
    SettingsControl, SettingsField, SettingsList, SettingsListAction, SettingsListHitTestInput,
    SettingsListHitTestResult, SettingsListLayoutMetrics, SettingsSection, SettingsValue,
};

use crate::render_model::UiCursor;

const TEST_VIEWPORT_WIDTH: u32 = 320;

#[test]
fn hit_target_for_hit_returns_row_target_from_same_contract()
-> Result<(), Box<dyn std::error::Error>> {
    let list = sample_settings();
    let target = list
        .hit_target_for_hit(
            SettingsListHitTestInput {
                pointer_x: toggle_control_center_x(),
                pointer_y: dark_field_center_y(),
                scroll_offset_y: 0,
            },
            TEST_VIEWPORT_WIDTH,
        )
        .ok_or_else(|| std::io::Error::other("dark toggle target missing"))?;

    assert_eq!(0, target.rect.x);
    assert_eq!(TEST_VIEWPORT_WIDTH, target.rect.width);
    assert_eq!(UiCursor::Pointer, target.cursor);
    assert_eq!(
        Some(SettingsList::field_node_id("dark")),
        target.hover_node_id
    );
    assert_eq!(
        Some(SettingsListAction::UpdateField {
            field_id: "dark".to_string(),
            value: SettingsValue::Bool(false),
        }),
        target.action
    );
    Ok(())
}

#[test]
fn interaction_for_hit_preserves_readonly_field_without_action() {
    let interaction = sample_settings().interaction_for_hit(
        SettingsListHitTestInput {
            pointer_x: text_entry_control_center_x(),
            pointer_y: theme_field_center_y(),
            scroll_offset_y: 0,
        },
        TEST_VIEWPORT_WIDTH,
    );

    assert_eq!(
        SettingsListHitTestResult::Field {
            field_id: "theme".to_string()
        },
        interaction.result
    );
    assert_eq!(UiCursor::Default, interaction.cursor);
    assert_eq!(None, interaction.hover_node_id);
    assert_eq!(None, interaction.hover_action);
    assert_eq!(None, interaction.action);
    assert_eq!(None, interaction.target);
}

#[test]
fn hit_target_for_hit_respects_scroll_offset_and_field_row() {
    let list = sample_settings();
    let target = list.hit_target_for_hit(
        SettingsListHitTestInput {
            pointer_x: toggle_control_center_x(),
            pointer_y: 4,
            scroll_offset_y: dark_field_center_y().saturating_sub(4),
        },
        TEST_VIEWPORT_WIDTH,
    );
    let label_target = list.hit_target_for_hit(
        SettingsListHitTestInput {
            pointer_x: metrics().field_control_x() - 1,
            pointer_y: dark_field_center_y(),
            scroll_offset_y: 0,
        },
        TEST_VIEWPORT_WIDTH,
    );

    assert!(target.is_some());
    assert!(label_target.is_some());
}

#[test]
fn hit_targets_expose_section_rect_inside_viewport_contract()
-> Result<(), Box<dyn std::error::Error>> {
    let list = sample_settings();
    let target = list
        .hit_targets(TEST_VIEWPORT_WIDTH)
        .into_iter()
        .find(|target| {
            matches!(
                &target.action,
                Some(SettingsListAction::ToggleSection { section_id }) if section_id == "display"
            )
        })
        .ok_or_else(|| std::io::Error::other("display section target missing"))?;

    assert_eq!(0, target.rect.x);
    assert_eq!(TEST_VIEWPORT_WIDTH, target.rect.width);
    assert_eq!(UiCursor::Pointer, target.cursor);
    assert_eq!(
        Some(SettingsListAction::ToggleSection {
            section_id: "display".to_string(),
        }),
        target.action
    );
    Ok(())
}

const fn toggle_control_center_x() -> u32 {
    SettingsListLayoutMetrics::DEFAULT.field_control_x()
        + SettingsListLayoutMetrics::DEFAULT.toggle_width() / 2
}

const fn text_entry_control_center_x() -> u32 {
    SettingsListLayoutMetrics::DEFAULT.field_control_x()
        + SettingsListLayoutMetrics::DEFAULT.text_entry_width() / 2
}

const fn metrics() -> SettingsListLayoutMetrics {
    SettingsListLayoutMetrics::DEFAULT
}

#[path = "target_contract_tests/field_contract_hit.rs"]
mod field_contract_hit;
use field_contract_hit::{dark_field_center_y, sample_settings, theme_field_center_y};
