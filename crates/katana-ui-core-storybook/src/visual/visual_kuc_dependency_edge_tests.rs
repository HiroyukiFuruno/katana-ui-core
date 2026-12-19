use katana_ui_core::interaction::MotionDurationToken;

use katana_ui_core::molecule::{
    CloseableTab, CloseableTabGroup, CloseableTabId, CloseableTabStrip, CloseableTabStripAction,
    CloseableTabStripEvent, ContextMenuItem, ContextMenuKeyboardInput, ContextMenuKeyboardIntent,
    ContextMenuKeyboardNavigator, ContextMenuTypeAheadBuffer, SettingsControl, SettingsField,
    SettingsList, SettingsListHitTestInput, SettingsListHitTestResult, SettingsSection,
};

use katana_ui_core::render_model::{UiCursor, UiNode, UiNodeKind};

use katana_ui_core::theme::MotionTokenSet;

const KEYBOARD_NAV_CASES: &[(ContextMenuKeyboardInput, ContextMenuKeyboardIntent)] = &[
    (
        ContextMenuKeyboardInput::ArrowDown,
        ContextMenuKeyboardIntent::MoveTo(0),
    ),
    (
        ContextMenuKeyboardInput::ArrowUp,
        ContextMenuKeyboardIntent::MoveTo(1),
    ),
    (
        ContextMenuKeyboardInput::Home,
        ContextMenuKeyboardIntent::MoveTo(0),
    ),
    (
        ContextMenuKeyboardInput::End,
        ContextMenuKeyboardIntent::MoveTo(1),
    ),
    (
        ContextMenuKeyboardInput::Enter,
        ContextMenuKeyboardIntent::Activate,
    ),
    (
        ContextMenuKeyboardInput::Space,
        ContextMenuKeyboardIntent::Activate,
    ),
    (
        ContextMenuKeyboardInput::Escape,
        ContextMenuKeyboardIntent::Close,
    ),
    (
        ContextMenuKeyboardInput::ArrowRight,
        ContextMenuKeyboardIntent::OpenSubmenu,
    ),
    (
        ContextMenuKeyboardInput::ArrowLeft,
        ContextMenuKeyboardIntent::CloseSubmenu,
    ),
];

#[test]
fn orphan_tab_remains_in_the_ui_tree() {
    let node = UiNode::from(
        CloseableTabStrip::new("Workspace")
            .tab(CloseableTab::new("orphan", "Orphan").group_id("missing")),
    );
    assert_eq!(1, node.children().len());
    assert_eq!(UiNodeKind::CloseableTab, node.children()[0].kind());
}

#[path = "visual_kuc_dependency_edge_tests/context_missing_tab.rs"]
mod context_missing_tab;
