#![cfg(feature = "egui")]

use egui::accesskit::Role;

use katana_ui_core::atom::TextArea;

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
    EguiTextCommandSurfacePresentation, EguiTextCommandSurfaceRootFactory, TabStripCorrelation,
    TabStripGroupCapabilities, TabStripGroupDescriptor, TabStripGroupTarget, TabStripProjection,
    TabStripProjectionLease, TabStripTabCapabilities, TabStripTabDescriptor, TabStripTabTarget,
    TabStripText, TextCommandSurfaceStyle,
};

use katana_ui_core::render_model::{UiStateId, UiTextSpan};

use katana_ui_core::text_surface::{
    TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

fn raw_input() -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1280.0, 720.0),
        )),
        ..Default::default()
    }
}

#[test]
fn public_tab_only_and_group_only_controls_are_horizontal() {
    assert_order(
        TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"tabs"))
            .tab(
                TabStripTabDescriptor::new(
                    TabStripTabTarget::from_opaque_bytes(b"a"),
                    TabStripText::new("A"),
                )
                .capabilities(TabStripTabCapabilities::new().selectable(true)),
            )
            .tab(
                TabStripTabDescriptor::new(
                    TabStripTabTarget::from_opaque_bytes(b"b"),
                    TabStripText::new("B"),
                )
                .capabilities(TabStripTabCapabilities::new().selectable(true)),
            ),
        &["A", "B"],
    );
    assert_order(
        TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"groups"))
            .group(
                TabStripGroupDescriptor::new(
                    TabStripGroupTarget::from_opaque_bytes(b"a"),
                    TabStripText::new("A"),
                )
                .capabilities(TabStripGroupCapabilities::new().collapsible(true)),
            )
            .group(
                TabStripGroupDescriptor::new(
                    TabStripGroupTarget::from_opaque_bytes(b"b"),
                    TabStripText::new("B"),
                )
                .capabilities(TabStripGroupCapabilities::new().collapsible(true)),
            ),
        &["A", "B"],
    );
}

#[path = "egui_tab_strip_mixed_order_issue_contract/order_public_root.rs"]
mod order_public_root;
use order_public_root::assert_order;
