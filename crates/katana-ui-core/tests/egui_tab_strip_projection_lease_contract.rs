#![cfg(feature = "egui")]

use std::fs;

use std::path::Path;

use katana_ui_core::egui::text_command_surface::{
    TabStripContextMenuPresentation, TabStripControlPresentation, TabStripCorrelation,
    TabStripGroupCapabilities, TabStripGroupDescriptor, TabStripGroupPopupPresentation,
    TabStripGroupTarget, TabStripMenuEntry, TabStripMenuOperation, TabStripNavigationPresentation,
    TabStripProjection, TabStripProjectionLease, TabStripProposal, TabStripProposalPort,
    TabStripProposalPortError, TabStripScrollPresentation, TabStripSurfaceCapabilities,
    TabStripSwatchDescriptor, TabStripSwatchTarget, TabStripTabCapabilities, TabStripTabDescriptor,
    TabStripTabTarget, TabStripText,
};

use katana_ui_core::molecule::RgbaColor;

struct AcceptingProposalPort;

#[test]
fn host_can_read_typed_rename_text_without_inspecting_opaque_targets() {
    let name = TabStripText::new("日本語 ⭐️");
    assert_eq!(name.as_str(), "日本語 ⭐️");
}

#[test]
fn public_boundary_constructs_nested_generic_projection_without_legacy_types() {
    let nested = TabStripGroupDescriptor::new(
        TabStripGroupTarget::from_opaque_bytes(b"nested-group"),
        TabStripText::new("子グループ"),
    )
    .tab(
        TabStripTabDescriptor::new(
            TabStripTabTarget::from_opaque_bytes(b"nested-tab"),
            TabStripText::new("⭐️"),
        )
        .capabilities(
            TabStripTabCapabilities::new()
                .active(true)
                .groupable(true)
                .virtual_tab(false),
        ),
    );
    let projection = TabStripProjection::new(
        3,
        TabStripCorrelation::from_opaque_bytes(b"opaque-correlation"),
    )
    .group(
        TabStripGroupDescriptor::new(
            TabStripGroupTarget::from_opaque_bytes(b"root-group"),
            TabStripText::new("ルート"),
        )
        .capabilities(
            TabStripGroupCapabilities::new()
                .collapsed(false)
                .collapsible(true)
                .menu_available(true),
        )
        .swatch(TabStripSwatchDescriptor::new(
            TabStripSwatchTarget::from_opaque_bytes(b"swatch"),
            RgbaColor::new(74, 144, 217, 255),
        ))
        .group(nested),
    )
    .capabilities(
        TabStripSurfaceCapabilities::new()
            .previous_available(true)
            .next_available(true)
            .overflow_available(true)
            .restore_available(true)
            .create_group_available(true),
    )
    .navigation(TabStripNavigationPresentation::new(
        TabStripControlPresentation::new(TabStripText::new("前へ"), TabStripText::new("前のタブ")),
        TabStripControlPresentation::new(TabStripText::new("次へ"), TabStripText::new("次のタブ")),
    ));
    let lease = TabStripProjectionLease::new(projection);
    assert_eq!(format!("{lease:?}"), "TabStripProjectionLease(..)");
    let _ = TabStripSwatchTarget::from_opaque_bytes(b"opaque-swatch");
}

#[test]
fn source_guard_rejects_legacy_aliases_and_wire_payload_shapes() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src/egui/text_command_surface/tab_strip_projection_lease.rs");
    let source = fs::read_to_string(&path).expect("tab-strip boundary source");
    let mut production = source
        .split("#[cfg(test)]")
        .next()
        .expect("production source")
        .to_owned();
    let module = path.with_extension("");
    for directory in [&module, &module.join("types")] {
        for entry in fs::read_dir(directory).expect("tab-strip modules") {
            let child = entry.expect("module entry").path();
            if child.extension().is_some_and(|ext| ext == "rs") && !child.ends_with("tests.rs") {
                production.push('\n');
                production.push_str(&fs::read_to_string(child).expect("tab-strip implementation"));
            }
        }
    }
    assert!(production.contains("pub struct TabStripProjectionLease {"));
    assert!(production.contains("pub struct TabStripTabTarget {"));
    for forbidden in [
        "Workspace",
        "CloseableTab",
        "SanitizedTab",
        "Serialize",
        "Deserialize",
        "PathBuf",
        "#derive(Clone)",
        "pub fn payload",
        "pub fn target",
        "pub fn label",
        "pub fn order",
    ] {
        assert!(
            !production.contains(forbidden),
            "forbidden boundary symbol/payload: {forbidden}"
        );
    }
}

#[test]
fn opaque_targets_can_be_retained_and_compared_without_exposing_payloads() {
    let tab = TabStripTabTarget::from_opaque_bytes(b"private-tab");
    let group = TabStripGroupTarget::from_opaque_bytes(b"private-group");
    let swatch = TabStripSwatchTarget::from_opaque_bytes(b"private-swatch");
    assert_eq!(tab, tab.clone());
    assert_eq!(group, group.clone());
    assert_eq!(swatch, swatch.clone());
    assert_ne!(tab, TabStripTabTarget::from_opaque_bytes(b"other-tab"));
    assert_ne!(
        group,
        TabStripGroupTarget::from_opaque_bytes(b"other-group")
    );
    assert_ne!(
        swatch,
        TabStripSwatchTarget::from_opaque_bytes(b"other-swatch")
    );
    assert!(!format!("{tab:?} {group:?} {swatch:?}").contains("private-"));
}

#[path = "egui_tab_strip_projection_lease_contract/accepting_proposal_port.rs"]
mod accepting_proposal_port;
