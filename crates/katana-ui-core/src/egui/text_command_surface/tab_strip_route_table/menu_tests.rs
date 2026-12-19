use super::super::tab_strip_proposal_port::TabStripProposalOperation;

use super::TabStripRouteTable;

use crate::egui::text_command_surface::{
    TabStripContextMenuPresentation, TabStripCorrelation, TabStripGroupCapabilities,
    TabStripGroupDescriptor, TabStripGroupPopupPresentation, TabStripGroupTarget,
    TabStripMenuEntry, TabStripMenuOperation, TabStripProjection, TabStripSurfaceCapabilities,
    TabStripSwatchDescriptor, TabStripSwatchTarget, TabStripTabCapabilities, TabStripTabDescriptor,
    TabStripTabTarget, TabStripText,
};

const BASIC_TAB_MENU_ACTION_COUNT: usize = 8;

const PROJECTION_REVISION: u64 = 11;

const PALETTE_COLOR: crate::molecule::RgbaColor =
    crate::molecule::RgbaColor::new(74, 144, 217, 255);

fn basic_tab_menu_actions()
-> [(&'static str, &'static str, TabStripMenuOperation); BASIC_TAB_MENU_ACTION_COUNT] {
    [
        ("Close", "Close tab", TabStripMenuOperation::RequestClose),
        (
            "Close others",
            "Close other tabs",
            TabStripMenuOperation::CloseOthers,
        ),
        (
            "Close all",
            "Close all tabs",
            TabStripMenuOperation::CloseAll,
        ),
        (
            "Close left",
            "Close tabs to the left",
            TabStripMenuOperation::CloseToLeft,
        ),
        (
            "Close right",
            "Close tabs to the right",
            TabStripMenuOperation::CloseToRight,
        ),
        (
            "Restore",
            "Restore closed tab",
            TabStripMenuOperation::RestoreClosed,
        ),
        ("Pin", "Pin tab", TabStripMenuOperation::SetPinned(true)),
        (
            "Create group",
            "Create group from tab",
            TabStripMenuOperation::CreateGroup,
        ),
    ]
}

fn group_popup_fixture() -> TabStripGroupPopupPresentation {
    let recolor_swatch = TabStripSwatchTarget::from_opaque_bytes(b"recolor-swatch");
    TabStripGroupPopupPresentation::new()
        .entry(TabStripMenuEntry::action(
            TabStripText::new("Ungroup"),
            TabStripText::new("Ungroup tabs"),
            TabStripMenuOperation::Ungroup,
        ))
        .entry(TabStripMenuEntry::action(
            TabStripText::new("Close group"),
            TabStripText::new("Close group"),
            TabStripMenuOperation::CloseGroup,
        ))
        .entry(TabStripMenuEntry::action(
            TabStripText::new("Green"),
            TabStripText::new("Use green group color"),
            TabStripMenuOperation::Recolor(recolor_swatch),
        ))
        .entry(TabStripMenuEntry::action(
            TabStripText::new("Invalid group entry"),
            TabStripText::new("Must not route"),
            TabStripMenuOperation::CloseAll,
        ))
}

#[path = "menu_tests/menu_routes_overlay.rs"]
mod menu_routes_overlay;
