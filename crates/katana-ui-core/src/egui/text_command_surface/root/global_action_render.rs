use super::super::accesskit_evidence::AccessKitTargetClass;
use super::global_actions::{KucGlobalActionEvent, KucGlobalActionsProjection};
use crate::egui::command_chrome::{CommandChromePaintStyle, CommandChromeRasterStyle};
use crate::egui::raster_extent::LogicalRasterExtent;
use crate::egui::tab_strip_paint::{TabStripPaintPlan, TabStripPaintTexture};
use crate::egui::texture_cache::{DEFAULT_TEXTURE_CACHE_CAPACITY, RgbaTextureCache};
use crate::render_model::{UiTextSpan, UiTextSpanStyle};
use crate::text_raster::{
    PlatformFontCatalog, PlatformTextRasterConfig, PlatformTextRasterError,
    PlatformTextRasterRequest, PlatformTextRasterizer,
};
use sha2::{Digest, Sha256};
use std::sync::Arc;

const ROW_HEIGHT: f32 = 28.0;
const PADDING: f32 = 10.0;

#[path = "global_action_render/menu.rs"]
mod menu;
#[path = "global_action_render/paint.rs"]
mod paint;
pub(super) use paint::ui_rect;
use paint::{GlobalActionRow, paint_row};

#[cfg(test)]
#[path = "global_action_render_tests.rs"]
mod tests;

pub(crate) struct KucGlobalActionsRenderer {
    rasterizer: PlatformTextRasterizer,
    textures: RgbaTextureCache,
    open: bool,
}

impl KucGlobalActionsRenderer {
    pub(super) fn new(
        catalog: Arc<PlatformFontCatalog>,
        config: PlatformTextRasterConfig,
    ) -> Result<Self, PlatformTextRasterError> {
        Ok(Self {
            rasterizer: PlatformTextRasterizer::with_catalog(catalog, config)?,
            textures: RgbaTextureCache::new(DEFAULT_TEXTURE_CACHE_CAPACITY),
            open: false,
        })
    }

    pub(super) fn show(
        &mut self,
        ui: &mut egui::Ui,
        root: &str,
        bounds: egui::Rect,
        canvas: egui::Rect,
        projection: &KucGlobalActionsProjection,
        enabled: bool,
        raster_style: &CommandChromeRasterStyle,
        paint_style: &CommandChromePaintStyle,
    ) -> Result<(Vec<KucGlobalActionEvent>, TabStripPaintPlan), PlatformTextRasterError> {
        let enabled = enabled && ui.is_enabled();
        let clip = ui.clip_rect();
        if !enabled && self.open {
            self.open = false;
            ui.ctx().request_repaint();
        }
        let mut operations = Vec::new();
        let mut events = Vec::new();
        let frame = menu::MenuFrame {
            root,
            bounds,
            canvas,
            projection,
            enabled,
            raster_style,
            paint_style,
        };
        let (trigger_bounds, width) = self.render_menu_trigger(ui, &frame, &mut operations)?;
        if self.open && ui.input(|input| input.key_pressed(egui::Key::Escape)) {
            self.open = false;
            ui.ctx().request_repaint();
        }
        if enabled {
            self.render_menu_entries(
                ui,
                &frame,
                clip,
                width,
                trigger_bounds,
                &mut operations,
                &mut events,
            )?;
        }
        Ok((
            events,
            TabStripPaintPlan {
                surface_bounds: ui_rect(canvas),
                operations,
            },
        ))
    }

    pub(super) fn is_open(&self) -> bool {
        self.open
    }

    fn raster(
        &mut self,
        value: &str,
        scale: f32,
        style: &CommandChromeRasterStyle,
    ) -> Result<TabStripPaintTexture, PlatformTextRasterError> {
        let raster = self.rasterizer.rasterize(&PlatformTextRasterRequest {
            spans: UiTextSpan::emoji_marked_spans(
                value,
                UiTextSpanStyle {
                    color_rgba: style.text_color_rgba,
                    ..Default::default()
                },
            ),
            font: style.font.clone(),
            fallback_color_rgba: style.text_color_rgba,
            line_height_px: style.line_height_px,
            max_width_px: None,
            scale_factor: scale,
        })?;
        let pixels: Vec<u8> = raster.rgba_pixels.iter().flatten().copied().collect();
        let identity = format!("kuc-global:{}", hex::encode(Sha256::digest(&pixels)));
        Ok(TabStripPaintTexture {
            identity,
            width: u32::try_from(raster.width).unwrap_or(u32::MAX),
            height: u32::try_from(raster.height).unwrap_or(u32::MAX),
            rgba_pixels: pixels,
        })
    }
}

fn activated(ui: &egui::Ui, response: &egui::Response, enabled: bool) -> bool {
    enabled && ui.is_enabled() && response.clicked()
}
