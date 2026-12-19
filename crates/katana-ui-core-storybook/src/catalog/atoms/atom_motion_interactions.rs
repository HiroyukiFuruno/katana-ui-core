use super::{StoryCatalog, StoryExample};

use katana_ui_core::atom;

use katana_ui_core::component::ComponentAction;

use katana_ui_core::interaction::{RgbaActionValue, UiAction, UiCallbackLog};

use katana_ui_core::render_model::{UiAnimationState, UiDimension, UiTone, UiVisualRole};

use katana_ui_core::{atom::SkeletonAnimation, layout};

const PROGRESS_PERCENT: u8 = 64;

const SLIDE_VALUE: &str = "42";

const COLOR_SWATCH_RED: u8 = 64;

const COLOR_SWATCH_GREEN: u8 = 128;

const COLOR_SWATCH_BLUE: u8 = 255;

const COLOR_SWATCH_ALPHA: u8 = 255;

const COLOR_SWATCH_HUE: u16 = 210;

const LOADING_PHASE: u16 = 2;

const SPINNER_PHASE: u16 = 3;

const SKELETON_WIDTH_PX: u16 = 220;

const SKELETON_HEIGHT_PX: u16 = 44;

const REDUCED_MOTION_LINE_COUNT: usize = 2;

const REDUCED_MOTION_LAST_LINE_RATIO: f32 = 0.62;

const REDUCED_MOTION_RADIUS_PX: u16 = 6;

const TEXT_LINE_COUNT: usize = 3;

const TEXT_LAST_LINE_RATIO: f32 = 0.58;

const COMPACT_RADIUS_PX: u16 = 4;

const AVATAR_SIZE_PX: u16 = 44;

const AVATAR_RADIUS_PX: u16 = 22;

const RECT_RADIUS_PX: u16 = 8;

const LINE_THICKNESS_PX: f32 = 8.0;

const LARGE_LINE_THICKNESS_PX: f32 = 12.0;

const WARNING_RADIUS_PX: u16 = 14;

const ASPECT_RATIO_WIDTH: u16 = 16;

const ASPECT_RATIO_HEIGHT: u16 = 9;

#[path = "atom_motion_interactions/skeleton.rs"]
mod skeleton;
pub(super) use skeleton::{
    color_swatch, loading_dots, progress_bar, slide_control, spinner, toggle,
};
use skeleton::{reduced_motion_skeleton, skeleton_preset_with_size};

#[path = "atom_motion_interactions/skeleton_variants.rs"]
mod skeleton_variants;
pub(super) use skeleton_variants::skeleton;
use skeleton_variants::skeleton_preset;
