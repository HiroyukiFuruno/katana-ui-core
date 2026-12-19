use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common, Block, ChipSpec, Rect, TextSpec};

use super::dedicated_dod_metrics as m;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

const STATUS_Y: usize = 92;

const STATUS_WIDTH: usize = 92;

const STATUS_HEIGHT: usize = 16;

const STATUS_GAP: usize = 8;

const COMBO_PRESET: usize = 1;

const NON_MACOS_PRESET: usize = 2;

const THEME_PRESET: usize = 3;

const LABEL_MACOS: &str = "macOS";

const LABEL_NON_MACOS: &str = "Windows/Linux";

const KEY_WIDTH: usize = m::PX_46;

const KEY_HEIGHT: usize = m::PX_24;

const KEY_X_0: usize = m::PX_98;

const KEY_X_1: usize = m::PX_152;

const KEY_X_2: usize = m::PX_206;

const MAC_KEY_Y: usize = m::PX_32;

const NON_MAC_KEY_Y: usize = m::PX_62;

const MAC_LABEL_Y: usize = m::PX_39;

const NON_MAC_LABEL_Y: usize = m::PX_69;

const MAC_MODIFIER_X: usize = m::PX_110;

const MAC_SHIFT_X: usize = m::PX_164;

const KEY_LETTER_X: usize = m::PX_218;

const NON_MAC_MODIFIER_X: usize = m::PX_108;

const NON_MAC_SHIFT_X: usize = m::PX_160;

const KEY_TEXT_SIZE: f32 = m::FONT_9;

const KEY_BLOCK_COUNT: usize = 6;

const KEY_RENDER_LABEL_COUNT: usize = 8;

#[cfg(test)]
const KEY_LABEL_COUNT: usize = 6;

#[cfg(test)]
const KEY_RECT_COUNT: usize = 6;

#[cfg(test)]
const MAC_MODIFIER_INDEX: usize = 0;

#[cfg(test)]
const MAC_SHIFT_INDEX: usize = 1;

#[cfg(test)]
const MAC_KEY_INDEX: usize = 2;

#[cfg(test)]
const NON_MAC_MODIFIER_INDEX: usize = 3;

#[cfg(test)]
const NON_MAC_SHIFT_INDEX: usize = 4;

#[cfg(test)]
const NON_MAC_KEY_INDEX: usize = 5;

#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct KeyCapLabelFit {
    pub(super) value: &'static str,
    pub(super) rect: Rect,
    pub(super) text_x: usize,
    pub(super) size: f32,
}

#[path = "dedicated_dod_molecule_key_cap/label.rs"]
mod label;
use label::{draw_status, inactive_platform_fill};

#[path = "dedicated_dod_molecule_key_cap/key_cap_label.rs"]
mod key_cap_label;
pub(super) use key_cap_label::key_cap;
#[cfg(test)]
pub(super) use key_cap_label::{key_cap_label_fits_for_test, key_cap_rects_for_test};
