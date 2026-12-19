use super::canvas::Canvas;

use super::text::TextRenderer;

use super::ui_tree_canvas_rgba::{packed_rgb, rgba_alpha, rgba_sample};

#[cfg(test)]
use super::ui_tree_canvas_types::CanvasBlitRequest;

use super::ui_tree_canvas_types::RgbaBlitRequest;

use katana_ui_core::facade::UiCoreFacade;

use std::cell::RefCell;

const TEXT_SIZE: f32 = 14.0;

const PIXEL_CENTER_OFFSET: f32 = 0.5;

thread_local! {
    static BODY_TEXT: RefCell<TextRenderer> =
        RefCell::new(TextRenderer::load(&UiCoreFacade::default(), "body"));
    static CODE_TEXT: RefCell<TextRenderer> =
        RefCell::new(TextRenderer::load(&UiCoreFacade::default(), "code"));
}

#[derive(Clone, Copy, Default)]
struct PhysicalImageTarget {
    left: usize,
    top: usize,
    width: usize,
    height: usize,
    visible_width: usize,
    visible_height: usize,
    visible_x_offset: usize,
    visible_y_offset: usize,
}

#[cfg(test)]
#[path = "ui_tree_canvas_extensions_tests.rs"]
mod tests;

#[path = "ui_tree_canvas_extensions/unclipped_physical_target.rs"]
mod unclipped_physical_target;

#[path = "ui_tree_canvas_extensions/rgba_text_blit.rs"]
mod rgba_text_blit;
#[cfg(test)]
use rgba_text_blit::source_has_retina_pixels;
