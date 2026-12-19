use super::artifact_compositor_blend::{self, RGBA_CHANNELS};

use super::artifact_compositor_geometry;

use super::artifact_compositor_hash;

use super::{
    ArtifactCompositeError, ArtifactCompositeFrame, ArtifactCompositeRequest, ArtifactPaintPlanRef,
};

use crate::egui::command_chrome::{CommandChromePaintOperationKind, CommandChromePaintPlan};

use crate::egui::context_menu::{ContextMenuPaintOperationKind, ContextMenuPaintPlan};

use crate::egui::diagnostics_list::{DiagnosticsListPaintOperationKind, DiagnosticsListPaintPlan};

use crate::egui::source_address_strip::{SourceAddressPaintOperationKind, SourceAddressPaintPlan};

use crate::egui::status_bar::{StatusBarPaintOperationKind, StatusBarPaintPlan};

use crate::egui::tab_strip_paint::{TabStripPaintOperationKind, TabStripPaintPlan};

use crate::egui::text_surface::{TextSurfacePaintOperationKind, TextSurfacePaintPlan};

use crate::render_model::UiRect;

#[path = "artifact_compositor_paint/texture.rs"]
mod texture;

fn paint_status_bar(
    pixels: &mut [u8],
    canvas: UiRect,
    plan: &StatusBarPaintPlan,
) -> Result<(), ArtifactCompositeError> {
    for operation in &plan.operations {
        let Some(clip) = artifact_compositor_geometry::clip_rect(
            canvas,
            plan.surface_bounds,
            operation.clip_bounds,
        )?
        else {
            continue;
        };
        match &operation.kind {
            StatusBarPaintOperationKind::Fill { bounds, color_rgba } => {
                artifact_compositor_blend::fill(pixels, canvas, clip, *bounds, *color_rgba)?;
            }
            StatusBarPaintOperationKind::Texture { bounds, texture } => {
                artifact_compositor_blend::texture(pixels, canvas, clip, *bounds, texture)?;
            }
        }
    }
    Ok(())
}

fn paint_diagnostics_list(
    pixels: &mut [u8],
    canvas: UiRect,
    plan: &DiagnosticsListPaintPlan,
) -> Result<(), ArtifactCompositeError> {
    for operation in &plan.operations {
        let Some(clip) = artifact_compositor_geometry::clip_rect(
            canvas,
            plan.surface_bounds,
            operation.clip_bounds,
        )?
        else {
            continue;
        };
        match &operation.kind {
            DiagnosticsListPaintOperationKind::Fill { bounds, color_rgba } => {
                artifact_compositor_blend::fill(pixels, canvas, clip, *bounds, *color_rgba)?;
            }
            DiagnosticsListPaintOperationKind::Texture { bounds, texture } => {
                artifact_compositor_blend::texture(pixels, canvas, clip, *bounds, texture)?;
            }
        }
    }
    Ok(())
}

fn paint_command_chrome(
    pixels: &mut [u8],
    canvas: UiRect,
    plan: &CommandChromePaintPlan,
) -> Result<(), ArtifactCompositeError> {
    for operation in &plan.operations {
        let Some(clip) = artifact_compositor_geometry::clip_rect(
            canvas,
            plan.surface_bounds,
            operation.clip_bounds,
        )?
        else {
            continue;
        };
        match &operation.kind {
            CommandChromePaintOperationKind::Fill { bounds, color_rgba } => {
                artifact_compositor_blend::fill(pixels, canvas, clip, *bounds, *color_rgba)?;
            }
            CommandChromePaintOperationKind::RoundedFill {
                bounds,
                color_rgba,
                radius_px,
            } => {
                artifact_compositor_blend::rounded_fill(
                    pixels,
                    canvas,
                    clip,
                    *bounds,
                    *color_rgba,
                    *radius_px,
                )?;
            }
            CommandChromePaintOperationKind::Texture { bounds, texture } => {
                artifact_compositor_blend::texture(pixels, canvas, clip, *bounds, texture)?;
            }
        }
    }
    Ok(())
}

fn paint_context_menu(
    pixels: &mut [u8],
    canvas: UiRect,
    plan: &ContextMenuPaintPlan,
) -> Result<(), ArtifactCompositeError> {
    for operation in &plan.operations {
        let Some(clip) = artifact_compositor_geometry::clip_rect(
            canvas,
            plan.surface_bounds,
            operation.clip_bounds,
        )?
        else {
            continue;
        };
        match &operation.kind {
            ContextMenuPaintOperationKind::Fill { bounds, color_rgba } => {
                artifact_compositor_blend::fill(pixels, canvas, clip, *bounds, *color_rgba)?;
            }
            ContextMenuPaintOperationKind::Texture { bounds, texture } => {
                artifact_compositor_blend::texture(pixels, canvas, clip, *bounds, texture)?;
            }
        }
    }
    Ok(())
}

#[path = "artifact_compositor_paint/paint.rs"]
mod paint;
pub(super) use paint::compose;
