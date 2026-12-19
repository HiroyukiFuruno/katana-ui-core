use super::{
    SettingsControl, SettingsField, SettingsList, SettingsListHitTestInput,
    SettingsListHitTestResult, SettingsListLayoutMetrics, SettingsSection,
};

use crate::render_model::UiCursor;

#[test]
fn hit_test_accounts_for_scroll_offset() {
    let action = sample_settings().hit_test(SettingsListHitTestInput {
        pointer_x: toggle_control_center_x(),
        pointer_y: 1,
        scroll_offset_y: dark_field_center_y() - 1,
    });

    assert_eq!(
        SettingsListHitTestResult::Field {
            field_id: "dark".to_string()
        },
        action
    );
}

#[test]
fn cursor_for_hit_uses_settings_row_interactive_contract() {
    let cursor = sample_settings().cursor_for_hit(SettingsListHitTestInput {
        pointer_x: toggle_control_center_x(),
        pointer_y: dark_field_center_y(),
        scroll_offset_y: 0,
    });

    assert_eq!(UiCursor::Pointer, cursor);
}

#[test]
fn cursor_for_hit_uses_pointer_for_field_label_inside_row() {
    let cursor = sample_settings().cursor_for_hit(SettingsListHitTestInput {
        pointer_x: metrics().field_control_x() - 1,
        pointer_y: dark_field_center_y(),
        scroll_offset_y: 0,
    });

    assert_eq!(UiCursor::Pointer, cursor);
}

#[test]
fn cursor_for_hit_uses_default_for_readonly_field_row() {
    let cursor = sample_settings().cursor_for_hit(SettingsListHitTestInput {
        pointer_x: text_entry_control_center_x(),
        pointer_y: theme_field_center_y(),
        scroll_offset_y: 0,
    });

    assert_eq!(UiCursor::Default, cursor);
}

const fn toggle_control_center_x() -> u32 {
    SettingsListLayoutMetrics::DEFAULT.field_control_x()
        + SettingsListLayoutMetrics::DEFAULT.toggle_width() / 2
}

const fn text_entry_control_center_x() -> u32 {
    SettingsListLayoutMetrics::DEFAULT.field_control_x()
        + SettingsListLayoutMetrics::DEFAULT.text_entry_width() / 2
}

fn sample_settings() -> SettingsList {
    SettingsList::new("settings").section(
        SettingsSection::new("display", "Display")
            .field(SettingsField::new(
                "dark",
                "Dark",
                SettingsControl::Toggle { checked: true },
            ))
            .field(SettingsField::new(
                "theme",
                "Theme",
                SettingsControl::Input {
                    value: "dark".to_string(),
                },
            )),
    )
}

#[path = "hit_contract_tests/hit_field_row.rs"]
mod hit_field_row;
use hit_field_row::{dark_field_center_y, metrics, theme_field_center_y};
