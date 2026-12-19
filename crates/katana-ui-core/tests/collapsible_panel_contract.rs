use katana_ui_core::atom::Text;

use katana_ui_core::molecule::structured::collapsible_panel::{
    CollapsiblePanel, CollapsiblePanelAction, CollapsiblePanelEvent, PanelMode, PanelSide,
    ResizableWidth,
};

use katana_ui_core::render_model::{UiDimension, UiNodeKind, UiTree, UiZIndex};

const WIDTH_MIN: u16 = 180;

const WIDTH_MAX: u16 = 420;

const WIDTH_DEFAULT: u16 = 240;

const WIDTH_CURRENT: u16 = 260;

const WIDTH_TOO_NARROW: u16 = 40;

const WIDTH_TOO_WIDE: u16 = 999;

const CONTAINER_WIDTH: u16 = 1200;

#[test]
fn toggle_expand_matches_accelerator_action_contract() {
    let mut panel = panel().mode(PanelMode::IconOnly);
    let events = panel.apply_action(CollapsiblePanelAction::ToggleExpand);

    assert_eq!(PanelMode::Expanded, panel.state().mode);
    assert!(matches!(
        events.as_slice(),
        [CollapsiblePanelEvent::ModeChanged {
            from: PanelMode::IconOnly,
            to: PanelMode::Expanded
        }]
    ));
}

#[test]
fn floating_overlay_keeps_main_width_and_uses_overlay_z_index() {
    let panel = panel().mode(PanelMode::FloatingOverlay);
    let tree = UiTree::new(panel.clone());
    let root = tree.root();

    assert_eq!(UiNodeKind::CollapsiblePanel, root.kind());
    assert_eq!(UiDimension::Px(WIDTH_CURRENT), root.props().common.width);
    assert_eq!(
        UiZIndex::Value(CollapsiblePanel::OVERLAY_Z_INDEX),
        root.props().common.z_index
    );
    assert_eq!(CONTAINER_WIDTH, panel.main_available_width(CONTAINER_WIDTH));
}

#[test]
fn rendered_width_matches_mode_without_image_regression() {
    let cases = [
        (PanelMode::Expanded, WIDTH_CURRENT, true),
        (PanelMode::IconOnly, 56, true),
        (PanelMode::Collapsed, 0, false),
        (PanelMode::FloatingOverlay, WIDTH_CURRENT, true),
    ];

    for (mode, expected_width, expected_visible) in cases {
        let tree = UiTree::new(panel().mode(mode));
        let root = tree.root();

        assert_eq!(UiDimension::Px(expected_width), root.props().common.width);
        assert_eq!(expected_visible, root.props().common.visible);
    }
}

#[test]
fn content_slot_keeps_child_state_separate() {
    let tree = UiTree::new(panel().content(Text::new("Explorer")));
    let root = tree.root();

    assert_eq!(1, root.children().len());
    assert_ne!(root.props().state_id, root.children()[0].props().state_id);
}

#[test]
fn expanded_toggle_and_unpinned_hover_policy_cover_remaining_state_paths() {
    let mut expanded_panel = panel().mode(PanelMode::Expanded).pinned(false);
    assert!(matches!(
        expanded_panel
            .apply_action(CollapsiblePanelAction::ToggleExpand)
            .as_slice(),
        [CollapsiblePanelEvent::ModeChanged {
            from: PanelMode::Expanded,
            to: PanelMode::Collapsed,
        }]
    ));
    assert!(
        expanded_panel
            .apply_action(CollapsiblePanelAction::HoverTrigger)
            .is_empty()
    );

    let mut hover = panel()
        .mode(PanelMode::IconOnly)
        .pinned(false)
        .expand_on_hover(true);
    assert!(
        !hover
            .apply_action(CollapsiblePanelAction::HoverTrigger)
            .is_empty()
    );
    assert!(
        hover
            .apply_action(CollapsiblePanelAction::HoverTrigger)
            .is_empty()
    );
}

#[path = "collapsible_panel_contract/panel_mode_hover.rs"]
mod panel_mode_hover;
use panel_mode_hover::panel;
