use super::editor_viewport_projection_lease::{
    EditorViewportProjectionLease, clamp_split_ratio_percent,
};

use super::navigation_paint::NavigationPainter;

use super::types::TextCommandSurfaceStyle;

use crate::egui::text_surface::{
    EguiTextSurfaceDrawLayer, TextSurfacePaintOperation, TextSurfacePaintOperationKind,
    TextSurfacePaintPlan, TextSurfacePaintTexture,
};

use crate::render_model::{UiImageSurfaceFit, UiRect};

use sha2::{Digest, Sha256};

const SPLIT_HANDLE_WIDTH: f32 = 6.0;

const RGBA_CHANNEL_COUNT: usize = 4;

const ALPHA_CHANNEL_INDEX: usize = 3;

pub(super) struct EditorViewportLayout {
    pub(super) document: egui::Rect,
    pub(super) preview: egui::Rect,
}

#[derive(Debug)]
pub(crate) struct EditorPreviewRootOutput {
    pub(super) paint_plan: TextSurfacePaintPlan,
    pub(super) scroll_offset: f32,
    pub(super) back_to_top_visible: bool,
}

fn retain_preview_texture(
    ui: &egui::Ui,
    preview: &crate::render_model::UiImageSurfaceProps,
    identity: &str,
    texture_slot: &mut Option<(String, egui::TextureId)>,
) {
    if texture_slot
        .as_ref()
        .is_none_or(|(current, _)| current != identity)
    {
        if let Some((_, expired)) = texture_slot.take() {
            ui.ctx().tex_manager().write().free(expired);
        }
        let image = egui::ColorImage::from_rgba_unmultiplied(
            [preview.width as usize, preview.height as usize],
            &preview.rgba,
        );
        let texture = ui.ctx().tex_manager().write().alloc(
            format!("kuc-editor-preview-{identity}"),
            egui::epaint::ImageData::Color(image.into()),
            egui::TextureOptions::LINEAR,
        );
        *texture_slot = Some((identity.to_owned(), texture));
    }
}

fn preview_paint_plan(
    rect: egui::Rect,
    destination: egui::Rect,
    preview: &crate::render_model::UiImageSurfaceProps,
    identity: String,
    background_rgba: [u8; RGBA_CHANNEL_COUNT],
) -> TextSurfacePaintPlan {
    let surface_bounds = ui_rect(rect);
    let texture_bounds = ui_rect(destination);
    TextSurfacePaintPlan {
        surface_bounds,
        viewport_bounds: surface_bounds,
        operations: vec![
            TextSurfacePaintOperation {
                layer: EguiTextSurfaceDrawLayer::Background,
                clip_bounds: surface_bounds,
                kind: TextSurfacePaintOperationKind::Fill {
                    bounds: surface_bounds,
                    color_rgba: background_rgba,
                },
            },
            TextSurfacePaintOperation {
                layer: EguiTextSurfaceDrawLayer::TextTexture,
                clip_bounds: surface_bounds,
                kind: TextSurfacePaintOperationKind::Texture {
                    bounds: texture_bounds,
                    texture: TextSurfacePaintTexture {
                        identity,
                        width: preview.width,
                        height: preview.height,
                        rgba_pixels: preview.rgba.clone(),
                    },
                },
            },
        ],
    }
}

fn fitted_rect(bounds: egui::Rect, width: u32, height: u32, fit: UiImageSurfaceFit) -> egui::Rect {
    if matches!(fit, UiImageSurfaceFit::Stretch) {
        return bounds;
    }
    let source = egui::vec2(width as f32, height as f32);
    let scale_x = bounds.width() / source.x;
    let scale_y = bounds.height() / source.y;
    let scale = match fit {
        UiImageSurfaceFit::Cover => scale_x.max(scale_y),
        UiImageSurfaceFit::Original => 1.0_f32.min(scale_x.min(scale_y)),
        UiImageSurfaceFit::Contain | UiImageSurfaceFit::Stretch => scale_x.min(scale_y),
    };
    egui::Rect::from_center_size(bounds.center(), source * scale)
}

fn ui_rect(bounds: egui::Rect) -> UiRect {
    UiRect::new(
        bounds.min.x.round() as i32,
        bounds.min.y.round() as i32,
        bounds.width().round().max(0.0) as u32,
        bounds.height().round().max(0.0) as u32,
    )
}

#[cfg(test)]
#[path = "editor_viewport_render_inline_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "editor_viewport_render_scroll_tests.rs"]
mod scroll_tests;

#[path = "editor_viewport_render/preview_paint.rs"]
mod preview_paint;
pub(super) use preview_paint::{layout, render_preview};
