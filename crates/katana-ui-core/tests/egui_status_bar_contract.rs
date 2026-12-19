#![cfg(feature = "egui")]

use katana_ui_core::egui::artifact_compositor::{
    ArtifactCanvasBounds, ArtifactCompositeRequest, ArtifactCompositor, ArtifactPaintPlanRef,
};

use katana_ui_core::egui::status_bar::{
    EguiStatusBarAdapter, StatusBarPaintOperationKind, StatusBarRenderStyle,
};

use katana_ui_core::molecule::{
    ProgressMeterShape, ProgressMeterSpec, StatusBar, StatusBarDensity, StatusBarEvent,
    StatusBarMode, StatusBarPopoverSpec, StatusBarSegment, StatusBarSegmentAlignment,
};

use katana_ui_core::render_model::{UiRect, UiTone};

use serde_json::{Value, json};

#[test]
fn long_popover_title_and_body_respect_texture_limit() -> Result<(), String> {
    let context = egui::Context::default();
    let mut adapter = EguiStatusBarAdapter::new("status-popover-texture-limit")
        .map_err(|error| error.to_string())?;
    let title = "長いpopover title ⭐️ ".repeat(40);
    let body = (1..=96)
        .map(|line| format!("popover body line {line:02} 日本語⭐️"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut status = StatusBar::new("状態")
        .mode(StatusBarMode::MultiSegment)
        .segment(
            StatusBarSegment::new("target", "対象").popover(StatusBarPopoverSpec::new(title, body)),
        );
    let mut warmup = frame_with_texture_limit(&context, &mut adapter, &mut status, 1024)?;
    warmup.textures_delta.clear();
    let mut status = with_open_popover(status, "target")?;
    let mut sizes = Vec::new();
    for _ in 0..3 {
        let mut output = frame_with_texture_limit(&context, &mut adapter, &mut status, 1024)?;
        sizes.extend(
            output
                .textures_delta
                .set
                .values()
                .flat_map(|deltas| deltas.iter().map(|delta| delta.image.resolution())),
        );
        output.textures_delta.clear();
    }
    assert!(!sizes.is_empty(), "popover must upload title/body textures");
    assert!(
        sizes
            .iter()
            .all(|[width, height]| *width <= 1024 && *height <= 1024),
        "popover texture sizes exceeded backend limit: {sizes:?}"
    );
    Ok(())
}

#[path = "egui_status_bar_contract/bar_status_popover.rs"]
mod bar_status_popover;

#[path = "egui_status_bar_contract/bar_status_open.rs"]
mod bar_status_open;
use bar_status_open::{status_bar, with_open_popover};

#[path = "egui_status_bar_contract/status_without.rs"]
mod status_without;

#[path = "egui_status_bar_contract/label_status_frame.rs"]
mod label_status_frame;
use label_status_frame::{frame, frame_with_texture_limit, rects_overlap};

#[path = "egui_status_bar_contract/progress_icon_tooltip_and.rs"]
mod progress_icon_tooltip_and;
