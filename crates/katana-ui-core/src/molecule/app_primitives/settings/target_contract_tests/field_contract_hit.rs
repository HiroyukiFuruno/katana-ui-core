use super::*;

#[test]
fn hit_targets_expose_setting_field_row_as_action_contract()
-> Result<(), Box<dyn std::error::Error>> {
    let list = sample_settings();
    let target = list
        .hit_targets(TEST_VIEWPORT_WIDTH)
        .into_iter()
        .find(|target| {
            matches!(
                &target.action,
                Some(SettingsListAction::UpdateField { field_id, .. }) if field_id == "dark"
            )
        })
        .ok_or_else(|| std::io::Error::other("dark toggle target missing"))?;
    let center_x = target.rect.x + target.rect.width / 2;
    let center_y = target.rect.y + target.rect.height / 2;

    assert_eq!(0, target.rect.x);
    assert_eq!(TEST_VIEWPORT_WIDTH, target.rect.width);
    assert_eq!(UiCursor::Pointer, target.cursor);
    assert_eq!(
        Some(SettingsList::field_node_id("dark")),
        target.hover_node_id
    );
    assert_eq!(
        Some(SettingsListAction::HoverField {
            field_id: "dark".to_string(),
            hovered: true,
        }),
        target.hover_action
    );
    assert_eq!(
        SettingsListHitTestResult::Field {
            field_id: "dark".to_string()
        },
        list.hit_test(SettingsListHitTestInput {
            pointer_x: center_x,
            pointer_y: center_y,
            scroll_offset_y: 0,
        })
    );
    assert_eq!(
        target.action,
        list.action_for_hit(SettingsListHitTestInput {
            pointer_x: center_x,
            pointer_y: center_y,
            scroll_offset_y: 0,
        })
    );
    Ok(())
}

#[test]
fn hit_target_for_field_returns_named_row_contract() -> Result<(), Box<dyn std::error::Error>> {
    let list = sample_settings();
    let target = list
        .hit_target_for_field("dark", TEST_VIEWPORT_WIDTH)
        .ok_or_else(|| std::io::Error::other("dark toggle target missing"))?;
    let center_x = target.rect.x + target.rect.width / 2;
    let center_y = target.rect.y + target.rect.height / 2;

    assert_eq!(0, target.rect.x);
    assert_eq!(TEST_VIEWPORT_WIDTH, target.rect.width);
    assert_eq!(UiCursor::Pointer, target.cursor);
    assert_eq!(
        Some(SettingsList::field_node_id("dark")),
        target.hover_node_id
    );
    assert_eq!(
        target.action,
        list.action_for_hit(SettingsListHitTestInput {
            pointer_x: center_x,
            pointer_y: center_y,
            scroll_offset_y: 0,
        })
    );
    Ok(())
}

#[test]
fn interaction_for_hit_returns_single_settings_contract() -> Result<(), Box<dyn std::error::Error>>
{
    let list = sample_settings();
    let interaction = list.interaction_for_hit(
        SettingsListHitTestInput {
            pointer_x: toggle_control_center_x(),
            pointer_y: dark_field_center_y(),
            scroll_offset_y: 0,
        },
        TEST_VIEWPORT_WIDTH,
    );
    let target = interaction
        .target
        .as_ref()
        .ok_or_else(|| std::io::Error::other("dark toggle target missing"))?;

    assert_eq!(
        SettingsListHitTestResult::Field {
            field_id: "dark".to_string()
        },
        interaction.result
    );
    assert_eq!(UiCursor::Pointer, interaction.cursor);
    assert_eq!(
        Some(SettingsList::field_node_id("dark")),
        interaction.hover_node_id
    );
    assert_eq!(
        Some(SettingsListAction::HoverField {
            field_id: "dark".to_string(),
            hovered: true,
        }),
        interaction.hover_action
    );
    assert_eq!(
        Some(SettingsListAction::UpdateField {
            field_id: "dark".to_string(),
            value: SettingsValue::Bool(false),
        }),
        interaction.action
    );
    assert_eq!(0, target.rect.x);
    assert_eq!(TEST_VIEWPORT_WIDTH, target.rect.width);
    Ok(())
}

pub(super) fn dark_field_center_y() -> u32 {
    metrics().title_height()
        + metrics().search_box_height()
        + metrics().section_height()
        + metrics().field_height() / 2
}

pub(super) fn theme_field_center_y() -> u32 {
    dark_field_center_y() + metrics().field_height()
}

pub(super) fn sample_settings() -> SettingsList {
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
