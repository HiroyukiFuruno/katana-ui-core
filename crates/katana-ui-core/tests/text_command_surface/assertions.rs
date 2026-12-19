use katana_ui_core::egui::artifact_compositor::{
    ArtifactCanvasBounds, ArtifactCompositeRequest, ArtifactCompositor, ArtifactPaintPlanRef,
};

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceChild, EguiTextCommandSurfaceOutput,
};

use katana_ui_core::render_model::UiRect;

use super::support::STAR_LABEL;

pub(crate) fn overlay_outside_point(output: &EguiTextCommandSurfaceOutput) -> egui::Pos2 {
    let panel_bounds = output
        .floating
        .as_ref()
        .expect("floating output")
        .record
        .as_ref()
        .expect("floating toolbar expected")
        .panel_bounds;
    let dropdown_bounds = output
        .floating
        .as_ref()
        .expect("floating output")
        .record
        .as_ref()
        .and_then(|record| {
            record
                .toolbar
                .dropdown
                .as_ref()
                .map(|dropdown| dropdown.bounds)
        });
    let point = egui::pos2(
        output.root_bounds.x as f32 + output.root_bounds.width as f32 - 8.0,
        output.root_bounds.y as f32 + output.root_bounds.height as f32 - 8.0,
    );
    assert!(point.x >= panel_bounds.x as f32 && point.y >= panel_bounds.y as f32);
    assert!(
        point.x
            < output
                .root_bounds
                .x
                .saturating_add_unsigned(output.root_bounds.width) as f32
            && point.y
                < output
                    .root_bounds
                    .y
                    .saturating_add_unsigned(output.root_bounds.height) as f32
    );
    assert!(
        !contains_point(&panel_bounds, point),
        "outside point must be outside floating panel"
    );
    if let Some(dropdown_bounds) = dropdown_bounds {
        assert!(
            !contains_point(&dropdown_bounds, point),
            "outside point must be outside dropdown panel"
        );
    }
    point
}

fn contains_point(bounds: &UiRect, point: egui::Pos2) -> bool {
    point.x >= bounds.x as f32
        && point.x < bounds.x.saturating_add_unsigned(bounds.width) as f32
        && point.y >= bounds.y as f32
        && point.y < bounds.y.saturating_add_unsigned(bounds.height) as f32
}

pub(crate) fn floating_dropdown_trigger(
    output: &EguiTextCommandSurfaceOutput,
) -> Option<egui::Pos2> {
    output
        .floating
        .as_ref()?
        .record
        .as_ref()?
        .toolbar
        .actions
        .iter()
        .find_map(|action| {
            action
                .secondary_trigger_bounds
                .or(Some(action.bounds))
                .map(center)
        })
}

pub(crate) fn composite_hash(
    output: &EguiTextCommandSurfaceOutput,
) -> Result<String, Box<dyn std::error::Error>> {
    let plans = output.artifact_paint_plans()?;
    Ok(ArtifactCompositor::compose(ArtifactCompositeRequest {
        canvas: ArtifactCanvasBounds::new(output.root_bounds),
        plans: &plans,
    })?
    .pixel_hash)
}

fn center(bounds: UiRect) -> egui::Pos2 {
    egui::pos2(
        bounds.x as f32 + bounds.width as f32 / 2.0,
        bounds.y as f32 + bounds.height as f32 / 2.0,
    )
}

#[path = "assertions/assert_artifact_accesskit.rs"]
mod assert_artifact_accesskit;
pub(crate) use assert_artifact_accesskit::{
    assert_accesskit, assert_artifact_output_contract, assert_floating_within_root, assert_inside,
    expected_artifact_order,
};
