use super::super::{assertions, fixtures, harness};

use katana_ui_core::egui::context_menu::{
    ContextMenuPaintOperationKind, ContextMenuPresentation, ContextMenuPresentationItem,
};

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurface, EguiTextCommandSurfaceAdapter, EguiTextCommandSurfaceChild,
    EguiTextCommandSurfaceOutput, EguiTextCommandSurfacePresentation,
};

use katana_ui_core::molecule::selection::{ContextMenuEvent, ContextMenuItemKind};

use katana_ui_core::render_model::UiIconProps;

use katana_ui_core::text_surface::TextSurfacePresentation;

fn controlled_presentation(
    surface: &EguiTextCommandSurface,
    context_menu: ContextMenuPresentation,
) -> EguiTextCommandSurfacePresentation {
    EguiTextCommandSurfacePresentation {
        text_state_id: None,
        text: TextSurfacePresentation::from_props(surface.text().props()),
        toolbar: None,
        floating: None,
        search: None,
        context_menu: Some(context_menu),
    }
}

fn assert_context_menu_opened(
    output: &EguiTextCommandSurfaceOutput,
) -> Result<(), Box<dyn std::error::Error>> {
    let menu = context_menu_record(output);
    assertions::assert_inside(menu.bounds, output.root_bounds);
    assert_eq!(
        output.artifact_order().last(),
        Some(&EguiTextCommandSurfaceChild::ContextMenu)
    );
    assertions::assert_artifact_output_contract(output)?;
    Ok(())
}

fn assert_context_artifact(
    output: &EguiTextCommandSurfaceOutput,
) -> Result<(), Box<dyn std::error::Error>> {
    let artifact = context_menu_output(output)
        .artifact
        .as_ref()
        .expect("context-menu artifact");
    assert!(artifact.paint_plan.operations.iter().any(|operation| {
        matches!(
            operation.kind,
            ContextMenuPaintOperationKind::Texture { ref texture, .. }
                if !texture.rgba_pixels.is_empty()
        )
    }));
    let plans = output.artifact_paint_plans()?;
    assert!(matches!(
        plans.last(),
        Some(katana_ui_core::egui::artifact_compositor::ArtifactPaintPlanRef::ContextMenu(_))
    ));
    Ok(())
}

fn assert_focus_restored(surface: &EguiTextCommandSurface, output: &EguiTextCommandSurfaceOutput) {
    assert!(surface.text().state().text_area.focused);
    assert!(output.text.record.frame.accessibility.root.focused);
}

fn context_menu_record(
    output: &EguiTextCommandSurfaceOutput,
) -> &katana_ui_core::egui::context_menu::EguiContextMenuFrameRecord {
    context_menu_output(output)
        .record
        .as_ref()
        .expect("root-owned context-menu record")
}

fn outside_point(output: &EguiTextCommandSurfaceOutput) -> egui::Pos2 {
    let root = output.root_bounds;
    let menu = context_menu_record(output).bounds;
    for point in [
        egui::pos2(root.x as f32 + 2.0, root.y as f32 + 2.0),
        egui::pos2(
            root.x.saturating_add_unsigned(root.width).saturating_sub(2) as f32,
            root.y as f32 + 2.0,
        ),
        egui::pos2(
            root.x as f32 + 2.0,
            root.y
                .saturating_add_unsigned(root.height)
                .saturating_sub(2) as f32,
        ),
        egui::pos2(
            root.x.saturating_add_unsigned(root.width).saturating_sub(2) as f32,
            root.y
                .saturating_add_unsigned(root.height)
                .saturating_sub(2) as f32,
        ),
    ] {
        if !contains(menu, point) {
            return point;
        }
    }
    panic!("root did not provide an outside point for the context menu");
}

fn contains(bounds: katana_ui_core::render_model::UiRect, point: egui::Pos2) -> bool {
    point.x >= bounds.x as f32
        && point.x < bounds.x.saturating_add_unsigned(bounds.width) as f32
        && point.y >= bounds.y as f32
        && point.y < bounds.y.saturating_add_unsigned(bounds.height) as f32
}

fn center(bounds: katana_ui_core::render_model::UiRect) -> egui::Pos2 {
    egui::pos2(
        bounds.x as f32 + bounds.width as f32 / 2.0,
        bounds.y as f32 + bounds.height as f32 / 2.0,
    )
}

fn text_surface_accesskit_id(
    full: &egui::FullOutput,
) -> Result<egui::accesskit::NodeId, Box<dyn std::error::Error>> {
    full.platform_output
        .accesskit_update
        .as_ref()
        .into_iter()
        .flat_map(|update| update.nodes.iter())
        .find_map(|(id, node)| {
            (node.role() == egui::accesskit::Role::MultilineTextInput).then_some(*id)
        })
        .ok_or_else(|| std::io::Error::other("TextSurface AccessKit root was absent").into())
}

#[path = "context_menu/menu_assert_closed.rs"]
mod menu_assert_closed;
use menu_assert_closed::{
    assert_context_menu_closed, assert_invalid_menu_icon_fails_closed, assert_menu_closed,
    assert_root_clamps_measured_menu, context_menu_output, menu_presentation,
};

#[path = "context_menu/run.rs"]
mod run;
pub(crate) use run::run;
