use super::canvas::Canvas;

pub(super) use super::dedicated_dod_common_blocks::{Block, draw_blocks};

use super::palette::VisualPalette;

use super::text::{TextRenderer, TextVerticalBox};

pub(super) const AREA_WIDTH: usize = 520;

pub(super) const AREA_HEIGHT: usize = 132;

pub(super) const TITLE_SIZE: f32 = 11.0;

pub(super) const BODY_SIZE: f32 = 10.0;

const ACCENT_WIDTH: usize = 4;

const TITLE_X_OFFSET: usize = 12;

const TITLE_Y_OFFSET: usize = 10;

const CHIP_TEXT_X_OFFSET: usize = 8;

const MIN_CROSS_ICON_SIZE: usize = 6;

const CROSS_ICON_ARM_DIVISOR: usize = 3;

pub(super) const TOKEN: u32 = 0x4ec9b0;

pub(super) const WARN: u32 = 0xd7ba7d;

pub(super) const DANGER: u32 = 0xf44747;

pub(super) const SUCCESS: u32 = 0x6a9955;

pub(super) const PURPLE: u32 = 0xc586c0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct TextSpec {
    x: usize,
    y: usize,
    size: f32,
    color: u32,
    value: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ChipSpec {
    rect: Rect,
    value: &'static str,
    fill: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Rect {
    pub(super) x: usize,
    pub(super) y: usize,
    pub(super) width: usize,
    pub(super) height: usize,
}

impl Rect {
    pub(super) const fn new(x: usize, y: usize, width: usize, height: usize) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub(super) const fn at(self, x: usize, y: usize) -> Self {
        Self {
            x: self.x + x,
            y: self.y + y,
            width: self.width,
            height: self.height,
        }
    }
}

#[path = "dedicated_dod_common/frame_chip_draw.rs"]
mod frame_chip_draw;
pub(super) use frame_chip_draw::{
    chip, cross_icon, draw_chips, draw_labels, fill, frame, frame_with_height, outline, preview,
};
