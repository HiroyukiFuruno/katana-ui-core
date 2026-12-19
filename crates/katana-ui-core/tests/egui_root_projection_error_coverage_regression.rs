#![cfg(feature = "egui")]

use katana_ui_core::atom::TextArea;

use katana_ui_core::egui::text_command_surface::{
    BreadcrumbProjectionLease, EditorViewportProjectionLease,
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfacePresentation,
    EguiTextCommandSurfaceRootFactory, KucDialogControls, KucDialogTarget,
    KucOpaqueHostEffectError, KucRootEventBatchContext, NavigationActionPort, NavigationEntry,
    NavigationPortError, NavigationTarget, PreviewControlsProjectionLease, PreviewOperation,
    SearchResultMode, SearchResultProjection, SelectionDialogProjection,
    SelectionDialogProjectionLease, TextCommandSurfaceStyle,
};

use katana_ui_core::render_model::{UiImageSurfaceProps, UiTextSpan};

use katana_ui_core::text_surface::{
    TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

const VIEWPORT: egui::Vec2 = egui::vec2(900.0, 600.0);

struct Port;

enum Projection {
    Preview,
    Breadcrumb,
}

fn frame(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
) -> (Result<(), String>, egui::FullOutput) {
    context.enable_accesskit();
    let mut result = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, VIEWPORT)),
            events,
            ..Default::default()
        },
        |ui| result = Some(root.show(ui).map(|_| ())),
    );
    output.textures_delta.clear();
    (
        result
            .expect("root show runs")
            .map_err(|error| error.to_string()),
        output,
    )
}

fn node(full: &egui::FullOutput, label: &str) -> egui::accesskit::NodeId {
    full.platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update
                .nodes
                .iter()
                .find_map(|(id, node)| (node.label() == Some(label)).then_some(*id))
        })
        .expect("preview control node")
}

fn click(node: egui::accesskit::NodeId) -> egui::Event {
    egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        action: egui::accesskit::Action::Click,
        target_node: node,
        target_tree: egui::accesskit::TreeId::ROOT,
        data: None,
    })
}

#[path = "egui_root_projection_error_coverage_regression/root_disabled_error.rs"]
mod root_disabled_error;
