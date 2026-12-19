#![cfg(feature = "egui")]

use std::time::Duration;

use katana_ui_core::atom::TextArea;

use katana_ui_core::egui::text_command_surface::{
    EditorViewportProjectionLease, EguiTextCommandSurfaceHostProjectionEncoder,
    EguiTextCommandSurfaceHostProjectionLease, EguiTextCommandSurfaceHostRoot,
    EguiTextCommandSurfacePresentation, EguiTextCommandSurfaceRootFactory,
    KucOpaqueHostEffectError, KucRootEventBatchContext, NavigationActionPort, NavigationEntry,
    NavigationPortError, NavigationTarget, PreviewControlsProjectionLease, PreviewOperation,
    TextCommandSurfaceStyle,
};

use katana_ui_core::render_model::{UiImageSurfaceProps, UiTextSpan};

use katana_ui_core::text_surface::{
    TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

const HOVER_DELAY: Duration = Duration::from_millis(300);

const VIEWPORT: egui::Vec2 = egui::vec2(900.0, 600.0);

struct Port;

fn bounds(output: &egui::FullOutput, label: &str) -> egui::Rect {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(_, node)| {
                (node.role() == egui::accesskit::Role::Button && node.label() == Some(label))
                    .then(|| node.bounds())
                    .flatten()
            })
        })
        .map(|bounds| {
            egui::Rect::from_min_max(
                egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
            )
        })
        .expect("preview control bounds")
}

fn has_label(output: &egui::FullOutput, label: &str) -> bool {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .is_some_and(|update| {
            update
                .nodes
                .iter()
                .any(|(_, node)| node.label() == Some(label))
        })
}

fn scheduled_delay(remaining: Duration) -> Duration {
    remaining
}

fn pointer(point: egui::Pos2) -> Vec<egui::Event> {
    vec![egui::Event::PointerMoved(point)]
}

#[test]
fn leaving_or_disabling_the_parent_cancels_a_pending_hover_open() {
    let context = context();
    let mut root = root();
    let initial = frame(&context, &mut root, true, 0.0, Vec::new());
    let point = bounds(&initial, "show outline").center();
    let outside = egui::pos2(VIEWPORT.x - 1.0, VIEWPORT.y - 1.0);

    let _ = frame(&context, &mut root, true, 1.0, pointer(point));
    let left = frame(&context, &mut root, true, 1.125, pointer(outside));
    assert!(!has_label(&left, "outline parent"));
    let after_leave = frame(&context, &mut root, true, 1.3125, Vec::new());
    assert!(!has_label(&after_leave, "outline parent"));

    let disabled_start = frame(&context, &mut root, false, 2.0, pointer(point));
    assert!(!has_label(&disabled_start, "outline parent"));
    let reenabled = frame(&context, &mut root, true, 2.3125, Vec::new());
    assert!(!has_label(&reenabled, "outline parent"));
}

#[path = "egui_preview_controls_hover_contract/delay.rs"]
mod delay;
use delay::{context, frame, root};
