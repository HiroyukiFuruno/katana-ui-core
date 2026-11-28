use super::types::TextCommandSurfaceStyle;
use crate::egui::raster_extent::LogicalRasterExtent;
use crate::egui::text_surface::{
    EguiTextSurfaceDrawLayer, TextSurfacePaintOperation, TextSurfacePaintOperationKind,
    TextSurfacePaintPlan, TextSurfacePaintTexture,
};
use crate::egui::texture_cache::{DEFAULT_TEXTURE_CACHE_CAPACITY, RgbaTextureCache};
use crate::render_model::{UiRect, UiTextSpan, UiTextSpanStyle};
use crate::text_raster::{
    PlatformTextRasterConfig, PlatformTextRasterRequest, PlatformTextRasterResources,
    PlatformTextRasterizer,
};
use sha2::{Digest, Sha256};

const RGBA_CHANNEL_COUNT: usize = 4;
const ALPHA_CHANNEL_INDEX: usize = 3;

pub(super) struct NavigationPainter {
    rasterizer: PlatformTextRasterizer,
    textures: RgbaTextureCache,
}

pub(super) fn ui_rect(rect: egui::Rect) -> UiRect {
    UiRect::new(
        rect.left().round() as i32,
        rect.top().round() as i32,
        rect.width().round().max(0.0) as u32,
        rect.height().round().max(0.0) as u32,
    )
}

impl NavigationPainter {
    pub(super) fn new() -> Self {
        Self::with_resources(&PlatformTextRasterResources::new(
            PlatformTextRasterConfig::default(),
        ))
    }

    pub(super) fn with_resources(resources: &PlatformTextRasterResources) -> Self {
        Self {
            rasterizer: resources.rasterizer(),
            textures: RgbaTextureCache::new(DEFAULT_TEXTURE_CACHE_CAPACITY),
        }
    }

    pub(super) fn label(
        &mut self,
        ui: &egui::Ui,
        plan: &mut TextSurfacePaintPlan,
        bounds: egui::Rect,
        label: &str,
        style: &TextCommandSurfaceStyle,
    ) -> Result<(), String> {
        self.label_clipped(ui, plan, bounds, bounds, label, style)
    }

    pub(super) fn label_clipped(
        &mut self,
        ui: &egui::Ui,
        plan: &mut TextSurfacePaintPlan,
        bounds: egui::Rect,
        clip_bounds: egui::Rect,
        label: &str,
        style: &TextCommandSurfaceStyle,
    ) -> Result<(), String> {
        self.paint_label(ui, plan, bounds, clip_bounds, label, style, false)
    }

    pub(super) fn centered_label(
        &mut self,
        ui: &egui::Ui,
        plan: &mut TextSurfacePaintPlan,
        bounds: egui::Rect,
        label: &str,
        style: &TextCommandSurfaceStyle,
    ) -> Result<(), String> {
        self.paint_label(ui, plan, bounds, bounds, label, style, true)
    }

    fn paint_label(
        &mut self,
        ui: &egui::Ui,
        plan: &mut TextSurfacePaintPlan,
        bounds: egui::Rect,
        clip_bounds: egui::Rect,
        label: &str,
        style: &TextCommandSurfaceStyle,
        centered: bool,
    ) -> Result<(), String> {
        let scale = ui.ctx().pixels_per_point();
        let raster = self
            .rasterizer
            .rasterize(&label_request(label, style, bounds.width(), scale))
            .map_err(|error| error.to_string())?;
        let rgba = raster
            .rgba_pixels
            .iter()
            .flatten()
            .copied()
            .collect::<Vec<_>>();
        let identity = hex::encode(Sha256::digest(&rgba));
        let handle =
            self.textures
                .texture_for_rgba(ui.ctx(), &identity, raster.width, raster.height, &rgba);
        let (width, height) = LogicalRasterExtent::size(&raster, scale);
        let size = egui::vec2(width as f32, height as f32);
        let image = if centered {
            egui::Rect::from_center_size(bounds.center(), size)
        } else {
            egui::Rect::from_min_size(bounds.min, size)
        };
        ui.painter().with_clip_rect(clip_bounds).image(
            handle.id(),
            image,
            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
            egui::Color32::WHITE,
        );
        plan.operations.push(TextSurfacePaintOperation {
            layer: EguiTextSurfaceDrawLayer::TextTexture,
            clip_bounds: ui_rect(clip_bounds),
            kind: TextSurfacePaintOperationKind::Texture {
                bounds: ui_rect(image),
                texture: TextSurfacePaintTexture {
                    identity,
                    width: raster.width as u32,
                    height: raster.height as u32,
                    rgba_pixels: rgba,
                },
            },
        });
        Ok(())
    }
    pub(super) fn background(
        ui: &egui::Ui,
        plan: &mut TextSurfacePaintPlan,
        bounds: egui::Rect,
        color: [u8; RGBA_CHANNEL_COUNT],
    ) {
        ui.painter().rect_filled(
            bounds,
            0.0,
            egui::Color32::from_rgba_unmultiplied(
                color[0],
                color[1],
                color[2],
                color[ALPHA_CHANNEL_INDEX],
            ),
        );
        plan.operations.push(TextSurfacePaintOperation {
            layer: EguiTextSurfaceDrawLayer::Background,
            clip_bounds: ui_rect(bounds),
            kind: TextSurfacePaintOperationKind::Fill {
                bounds: ui_rect(bounds),
                color_rgba: color,
            },
        });
    }
}

fn label_request(
    label: &str,
    style: &TextCommandSurfaceStyle,
    width: f32,
    scale: f32,
) -> PlatformTextRasterRequest {
    PlatformTextRasterRequest {
        spans: UiTextSpan::emoji_marked_spans(
            label,
            UiTextSpanStyle {
                color_rgba: style.chrome_raster.text_color_rgba,
                ..Default::default()
            },
        ),
        font: style.chrome_raster.font.clone(),
        fallback_color_rgba: style.chrome_raster.text_color_rgba,
        line_height_px: style.chrome_raster.line_height_px,
        max_width_px: Some(width),
        scale_factor: scale,
    }
}
