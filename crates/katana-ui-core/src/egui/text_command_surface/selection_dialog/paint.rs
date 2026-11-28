use super::super::TextCommandSurfaceStyle;
use super::super::accesskit_evidence::{AccessKitTargetClass, publish_labeled_button_accesskit};
use crate::egui::text_surface::{
    EguiTextSurfaceDrawLayer, TextSurfacePaintOperation, TextSurfacePaintOperationKind,
    TextSurfacePaintTexture,
};
use crate::egui::texture_cache::{DEFAULT_TEXTURE_CACHE_CAPACITY, RgbaTextureCache};
use crate::egui::texture_tiles::texture_tiles;
use crate::render_model::UiRect;
use crate::text_raster::{
    PlatformTextRasterRequest, PlatformTextRasterResources, PlatformTextRasterizer,
};
use sha2::{Digest, Sha256};

const HORIZONTAL_PADDING: f32 = 8.0;
const VERTICAL_PADDING: f32 = 6.0;
const MINIMUM_HIT_HEIGHT: f32 = 28.0;
const ALPHA_CHANNEL: usize = crate::render_model::RGBA_CHANNEL_COUNT - 1;

mod label;
mod text;
use text::{DialogText, styled_spans};

pub(super) struct DialogPainter {
    rasterizer: PlatformTextRasterizer,
    textures: RgbaTextureCache,
}

impl DialogPainter {
    pub(super) fn new(resources: &PlatformTextRasterResources) -> Self {
        Self {
            rasterizer: resources.rasterizer(),
            textures: RgbaTextureCache::new(DEFAULT_TEXTURE_CACHE_CAPACITY),
        }
    }

    pub(super) fn label(
        &mut self,
        ui: &mut egui::Ui,
        text: &str,
        key: &str,
        enabled: bool,
        interactive: bool,
        selected: bool,
        style: &TextCommandSurfaceStyle,
        operations: &mut Vec<TextSurfacePaintOperation>,
    ) -> Result<egui::Response, String> {
        self.draw_label(
            ui,
            DialogText {
                value: text,
                highlights: &[],
            },
            key,
            enabled,
            interactive,
            selected,
            style,
            operations,
        )
    }

    pub(super) fn highlighted_button(
        &mut self,
        ui: &mut egui::Ui,
        text: (&str, &[(usize, usize)]),
        key: &str,
        enabled: bool,
        selected: bool,
        style: &TextCommandSurfaceStyle,
        operations: &mut Vec<TextSurfacePaintOperation>,
    ) -> Result<egui::Response, String> {
        self.draw_label(
            ui,
            DialogText {
                value: text.0,
                highlights: text.1,
            },
            key,
            enabled,
            true,
            selected,
            style,
            operations,
        )
    }

    pub(super) fn snippet(
        &mut self,
        ui: &mut egui::Ui,
        text: (&str, &[(usize, usize)]),
        key: &str,
        style: &TextCommandSurfaceStyle,
        operations: &mut Vec<TextSurfacePaintOperation>,
    ) -> Result<egui::Response, String> {
        self.draw_label(
            ui,
            DialogText {
                value: text.0,
                highlights: text.1,
            },
            key,
            true,
            false,
            false,
            style,
            operations,
        )
    }

    fn draw_label(
        &mut self,
        ui: &mut egui::Ui,
        text: DialogText<'_>,
        key: &str,
        enabled: bool,
        interactive: bool,
        selected: bool,
        style: &TextCommandSurfaceStyle,
        operations: &mut Vec<TextSurfacePaintOperation>,
    ) -> Result<egui::Response, String> {
        let scale = ui.ctx().pixels_per_point();
        let width = ui.available_width().max(1.0);
        let raster = self.rasterize_label(text, style, width, scale)?;
        let text = text.value;
        let size = egui::vec2(
            width,
            (raster.height as f32 / scale + VERTICAL_PADDING * 2.0).max(MINIMUM_HIT_HEIGHT),
        );
        let (bounds, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        let response = ui.interact(
            bounds,
            ui.scope_id().with(key),
            if interactive && enabled {
                egui::Sense::click()
            } else {
                egui::Sense::hover()
            },
        );
        let background = if selected || (interactive && response.hovered()) {
            style.text_paint.selection_rgba
        } else {
            style.text_paint.background_rgba
        };
        ui.painter().rect_filled(
            bounds,
            2.0,
            egui::Color32::from_rgba_unmultiplied(
                background[0],
                background[1],
                background[2],
                background[ALPHA_CHANNEL],
            ),
        );
        operations.push(fill(bounds, ui.clip_rect(), background));
        self.paint_label_texture(ui, bounds, scale, raster, operations);
        Self::publish_label(ui, &response, text, key, enabled, interactive, bounds);
        Ok(response)
    }
}

pub(super) fn activated(ui: &egui::Ui, response: &egui::Response) -> bool {
    response.clicked()
        || (response.has_focus()
            && ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Enter)))
        || ui.input(|input| {
            input.events.iter().any(|event| {
                matches!(event,
            egui::Event::AccessKitActionRequest(request)
                if request.action == egui::accesskit::Action::Click
                    && request.target_node == egui::accesskit::NodeId(response.id.value()))
            })
        })
}

pub(super) fn rect(value: egui::Rect) -> UiRect {
    UiRect::new(
        value.min.x.round() as i32,
        value.min.y.round() as i32,
        value.width().max(0.0).round() as u32,
        value.height().max(0.0).round() as u32,
    )
}

pub(super) fn fill(
    bounds: egui::Rect,
    clip: egui::Rect,
    color_rgba: [u8; crate::render_model::RGBA_CHANNEL_COUNT],
) -> TextSurfacePaintOperation {
    TextSurfacePaintOperation {
        layer: EguiTextSurfaceDrawLayer::Background,
        clip_bounds: rect(clip),
        kind: TextSurfacePaintOperationKind::Fill {
            bounds: rect(bounds),
            color_rgba,
        },
    }
}
