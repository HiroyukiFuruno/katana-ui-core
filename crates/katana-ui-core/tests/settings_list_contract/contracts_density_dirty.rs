use super::*;

#[test]
fn density_section_icon_footer_and_dirty_visualization_render_contracts() {
    let list = SettingsList::new("Settings")
        .density(SettingsListDensity::Compact)
        .dirty_visualization(SettingsDirtyVisualization::Marker)
        .section(
            SettingsSection::new("appearance", "Appearance")
                .icon("settings")
                .footer("Restart required")
                .field(
                    field(
                        "theme",
                        SettingsControl::Select {
                            options: options(),
                            selected: "dark".to_string(),
                        },
                    )
                    .description("Applied to all windows")
                    .reset_to_default(SettingsValue::Text("light".to_string())),
                ),
        );

    let tree = UiTree::new(list);

    assert_eq!(UiSize::Small, tree.root().props().size);
    assert_eq!(UiVariant::Outline, tree.root().props().variant);
    assert!(
        tree.root()
            .props()
            .style_classes
            .contains(&"settings-density-compact".to_string())
    );
    assert!(contains_node(&tree, UiNodeKind::Icon, "settings"));
    assert!(contains_node(&tree, UiNodeKind::Text, "Restart required"));
    assert!(contains_node(
        &tree,
        UiNodeKind::Text,
        "Applied to all windows"
    ));
    assert!(contains_node(&tree, UiNodeKind::Button, "Reset"));
}

#[test]
fn footer_outside_hit_and_non_color_picker_value_are_safe() {
    let list = SettingsList::new("Settings").section(
        SettingsSection::new("appearance", "Appearance")
            .footer("Restart required")
            .field(field(
                "color",
                SettingsControl::ColorPicker {
                    color: SettingsValue::Text("invalid".to_string()),
                },
            )),
    );

    assert_eq!(110, list.content_height());
    assert_eq!(
        SettingsListHitTestResult::None,
        list.hit_test(SettingsListHitTestInput {
            pointer_x: 10,
            pointer_y: 100,
            scroll_offset_y: 0,
        })
    );
    let outside = list.interaction_for_hit(
        SettingsListHitTestInput {
            pointer_x: 10,
            pointer_y: 500,
            scroll_offset_y: 0,
        },
        320,
    );
    assert_eq!(SettingsListHitTestResult::None, outside.result);
    assert!(outside.action.is_none());
    assert!(outside.target.is_none());
    assert!(list.hit_target_for_field("missing", 320).is_none());

    let tree = UiTree::new(list);
    assert!(contains_node(&tree, UiNodeKind::Text, "rgba(0, 0, 0, 0)"));
}

#[test]
fn density_and_dirty_visualization_variants_have_numeric_rendering_contracts() {
    let density_cases = [
        (
            SettingsListDensity::Compact,
            UiSize::Small,
            "settings-density-compact",
        ),
        (
            SettingsListDensity::Default,
            UiSize::Medium,
            "settings-density-default",
        ),
        (
            SettingsListDensity::Spacious,
            UiSize::Large,
            "settings-density-spacious",
        ),
    ];
    let dirty_cases = [
        (SettingsDirtyVisualization::None, UiVariant::Plain),
        (SettingsDirtyVisualization::Marker, UiVariant::Outline),
        (SettingsDirtyVisualization::Highlight, UiVariant::Filled),
    ];

    for (density, size, class_name) in density_cases {
        let tree = UiTree::new(
            SettingsList::new("Settings")
                .density(density)
                .section(SettingsSection::new("general", "General")),
        );
        assert_eq!(size, tree.root().props().size);
        assert!(
            tree.root()
                .props()
                .style_classes
                .contains(&class_name.to_string())
        );
    }
    for (dirty_visualization, variant) in dirty_cases {
        let tree = UiTree::new(
            SettingsList::new("Settings")
                .dirty_visualization(dirty_visualization)
                .section(SettingsSection::new("general", "General")),
        );
        assert_eq!(variant, tree.root().props().variant);
    }
}

pub(super) fn contains_node(tree: &UiTree, kind: UiNodeKind, label: &str) -> bool {
    contains_node_inner(tree.root(), kind, label)
}

pub(super) fn contains_node_inner(node: &UiNode, kind: UiNodeKind, label: &str) -> bool {
    node.kind() == kind && node.props().label == label
        || node
            .children()
            .iter()
            .any(|child| contains_node_inner(child, kind, label))
}
