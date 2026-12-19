use katana_ui_core::atom::Text;

use katana_ui_core::component::ComponentAction;

use katana_ui_core::interaction::UiAction;

use katana_ui_core::render_model::{UiNode, UiNodeKind, UiTree, UiVariant};

use katana_ui_core::widget::atoms::{
    KeyCombo, KeyKind, KeyModifiers, RuntimePlatform, ShortcutCombo, Skeleton, SkeletonAnimation,
    SkeletonShape,
};

use katana_ui_core::widget::molecules::{
    CollapsiblePanel, CollapsiblePanelWidth, CollapsibleSidebar, MotionPrimitive,
    MotionPrimitiveKind, MotionSpec, PanelMode, ReducedMotionPolicy, ResizableWidth,
    RowHeightProvider, SettingsControl, SettingsControlKind, SettingsControlOption,
    SettingsDirtyVisualization, SettingsField, SettingsList, SettingsListEvent, SettingsSection,
    SettingsValue, ShortcutCheatsheet, ShortcutCheatsheetAction, ShortcutCheatsheetEvent,
    ShortcutCheatsheetGroup, ShortcutCheatsheetItem, SidebarEvent, SidebarMode, SkeletonCluster,
    StartupState, StartupStatePanel, StartupStatePanelAction, StartupStatePanelEvent,
    VirtualizationConfig, VirtualizedEvent, VirtualizedList, VirtualizedTree,
    WindowControlButtonGroup, WindowControlButtonGroupAction, WindowControlButtonGroupEvent,
    WindowControlButtonGroupOptions, WindowControlKind, WindowControlSize, WindowControlVisibility,
    WindowControlsPosition,
};

#[test]
fn skeleton_and_motion_make_passive_and_reduced_motion_contract_explicit() {
    let skeleton = Skeleton::new("Avatar", SkeletonShape::Circle)
        .animation(SkeletonAnimation::Shimmer)
        .reduced_motion(true);
    assert_eq!(SkeletonAnimation::None, skeleton.effective_animation());

    let cluster = SkeletonCluster::new("Loading").item(skeleton);
    let tree = UiTree::new(cluster);
    assert_eq!(UiNodeKind::SkeletonCluster, tree.root().kind());
    assert_eq!("Loading", tree.root().props().accessibility_label);

    let spec = MotionSpec::new(
        MotionPrimitiveKind::Slide,
        180,
        12,
        ReducedMotionPolicy::Respect,
    );
    let mut motion = MotionPrimitive::new("Panel motion", spec);
    let reduce = UiAction::reduced_motion(motion.state_id().clone(), true);
    assert!(motion.apply_action(&reduce).handled);
    assert_eq!(0, motion.effective_duration_ms());
    let tick = motion.apply_action(&UiAction::animation_tick(motion.state_id().clone(), 75));
    assert!(tick.handled);
    assert_eq!(75, tick.after.animation_phase);
    assert!(
        !motion
            .apply_action(&UiAction::focus(motion.state_id().clone()))
            .handled
    );
    assert!(
        !motion
            .apply_action(&UiAction::animation_tick(
                katana_ui_core::render_model::UiStateId::new("other-motion"),
                90,
            ))
            .handled
    );
    let motion_node = UiNode::from(motion);
    assert_eq!(UiNodeKind::MotionPrimitive, motion_node.kind());
    assert_eq!(75, motion_node.props().interaction.animation_phase);
}

#[path = "app_primitives_contract/settings_controls_cover_all.rs"]
mod settings_controls_cover_all;

#[path = "app_primitives_contract/sidebar_handles_all_modes.rs"]
mod sidebar_handles_all_modes;

#[path = "app_primitives_contract/typed_event_events.rs"]
mod typed_event_events;
