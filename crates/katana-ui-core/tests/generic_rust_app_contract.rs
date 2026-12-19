use katana_ui_core::component::{ComponentAction, ComponentTree};

use katana_ui_core::interaction::UiAction;

use katana_ui_core::panel::{Panel, PanelRegion};

use katana_ui_core::render_model::{UiNode, UiNodeId, UiNodeKind, UiStateId};

use katana_ui_core::theme::ThemeSnapshot;

use katana_ui_core::widget::atoms::{Button, Input, TextArea, TextAreaAction, TextAreaEvent};

use katana_ui_core::widget::molecules::{
    CloseableTab, CloseableTabGroup, CloseableTabGroupId, CloseableTabGroupTarget, CloseableTabId,
    CloseableTabScrollConfig, CloseableTabScrollPlanner, CloseableTabStrip,
    CloseableTabStripAction, CloseableTabStripEvent, MeasuredCloseableTab,
};

#[path = "generic_rust_app_contract/support.rs"]
mod support;

#[test]
fn generic_app_tabs_support_add_close_move_group_and_pin_contracts() {
    let mut tabs = CloseableTabStrip::new("workspace")
        .group(CloseableTabGroup::new("docs", "Docs"))
        .tab(CloseableTab::new("pinned", "Pinned").pinned(true))
        .tab(CloseableTab::new("draft", "Draft").group_id("docs"))
        .active_tab_id("draft");

    let added = tabs.apply_action(CloseableTabStripAction::AddTab {
        tab: CloseableTab::new("scratch", "Scratch"),
        activate: true,
    });
    tabs.apply_action(CloseableTabStripAction::MoveTab {
        tab_id: CloseableTabId::new("scratch"),
        to_visual_index: 2,
    });
    tabs.apply_action(CloseableTabStripAction::UnpinTab {
        tab_id: CloseableTabId::new("pinned"),
    });
    let closed = tabs.apply_action(CloseableTabStripAction::CloseTab {
        tab_id: CloseableTabId::new("pinned"),
    });

    assert_eq!(
        vec![CloseableTabStripEvent::TabAdded {
            tab_id: CloseableTabId::new("scratch")
        }],
        added
    );
    assert_eq!(
        vec![CloseableTabStripEvent::TabClosed {
            tab_id: CloseableTabId::new("pinned")
        }],
        closed
    );
    assert_eq!(2, tabs.options().tabs.len());
    assert_eq!(
        Some(&CloseableTabId::new("scratch")),
        tabs.state().active_tab_id.as_ref()
    );
}

#[test]
fn generic_app_tab_group_mutations_keep_invalid_and_idempotent_actions_as_noops() {
    let mut tabs = CloseableTabStrip::new("workspace")
        .group(CloseableTabGroup::new("docs", "Docs"))
        .group(CloseableTabGroup::new("review", "Review"))
        .tab(CloseableTab::new("pinned", "Pinned").pinned(true))
        .tab(CloseableTab::new("editor", "Editor").group_id("docs"))
        .tab(CloseableTab::new("preview", "Preview").group_id("review"));
    let missing_tab = CloseableTabId::new("missing");
    let missing_group = CloseableTabGroupId::new("missing");

    for action in [
        CloseableTabStripAction::PinTab {
            tab_id: missing_tab.clone(),
        },
        CloseableTabStripAction::PinTab {
            tab_id: CloseableTabId::new("pinned"),
        },
        CloseableTabStripAction::MoveToGroup {
            tab_id: missing_tab,
            target: CloseableTabGroupTarget::Ungrouped,
        },
        CloseableTabStripAction::ToggleGroupCollapse {
            group_id: missing_group.clone(),
        },
        CloseableTabStripAction::MoveGroup {
            group_id: missing_group.clone(),
            to_index: 0,
        },
        CloseableTabStripAction::MoveGroup {
            group_id: CloseableTabGroupId::new("docs"),
            to_index: 0,
        },
        CloseableTabStripAction::RenameGroup {
            group_id: missing_group.clone(),
            label: "Missing".to_string(),
        },
        CloseableTabStripAction::RenameGroup {
            group_id: CloseableTabGroupId::new("docs"),
            label: "Docs".to_string(),
        },
        CloseableTabStripAction::SetGroupColor {
            group_id: missing_group.clone(),
            color: "#fff".to_string(),
        },
        CloseableTabStripAction::SetGroupColor {
            group_id: CloseableTabGroupId::new("docs"),
            color: String::new(),
        },
        CloseableTabStripAction::Ungroup {
            group_id: missing_group.clone(),
        },
        CloseableTabStripAction::CloseGroup {
            group_id: missing_group.clone(),
        },
        CloseableTabStripAction::HoverCollapsedGroupForDrop {
            group_id: CloseableTabGroupId::new("docs"),
            elapsed_ms: 0,
        },
        CloseableTabStripAction::HoverCollapsedGroupForDrop {
            group_id: missing_group,
            elapsed_ms: u16::MAX,
        },
        CloseableTabStripAction::HoverCollapsedGroupForDrop {
            group_id: CloseableTabGroupId::new("docs"),
            elapsed_ms: u16::MAX,
        },
    ] {
        assert!(tabs.apply_action(action).is_empty());
    }
}

#[path = "generic_rust_app_contract/app_generic_tab.rs"]
mod app_generic_tab;

#[path = "generic_rust_app_contract/app_generic_can.rs"]
mod app_generic_can;
