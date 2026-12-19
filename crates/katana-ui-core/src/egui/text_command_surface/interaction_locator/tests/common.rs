use super::super::targets::{accesskit_class, evidence_for};

use super::super::types::{KucInteractionActionClass, LocatorTarget, TextSelectionGeometry};

use super::super::{
    AccessKitEvidence, HashSet, KucInteractionLocator, KucInteractionSelector, RefCell,
};

pub(crate) const ZERO_I32: i32 = 0;

pub(crate) const ZERO_F32: f32 = 0.0;

pub(crate) const ONE_U64: u64 = 1;

pub(crate) const FRAME_STEP_ONE: u64 = ONE_U64;

pub(crate) const FRAME_STEP_TWO: u64 = FRAME_STEP_ONE + FRAME_STEP_ONE;

pub(crate) const FRAME_STEP_THREE: u64 = FRAME_STEP_TWO + FRAME_STEP_ONE;

pub(crate) const FRAME_STEP_FOUR: u64 = FRAME_STEP_TWO + FRAME_STEP_TWO;

pub(crate) const FRAME_STEP_FIVE: u64 = FRAME_STEP_THREE + FRAME_STEP_TWO;

pub(crate) const FRAME_STEP_SIX: u64 = FRAME_STEP_THREE + FRAME_STEP_THREE;

pub(crate) const FRAME_STEP_SEVEN: u64 = FRAME_STEP_FIVE + FRAME_STEP_TWO;

pub(crate) const FRAME_STEP_EIGHT: u64 = FRAME_STEP_FOUR + FRAME_STEP_FOUR;

pub(crate) const FRAME_STEP_NINE: u64 = FRAME_STEP_FIVE + FRAME_STEP_FOUR;

pub(crate) const FRAME_STEP_TEN: u64 = FRAME_STEP_FIVE + FRAME_STEP_FIVE;

pub(crate) const FRAME_STEP_ELEVEN: u64 = FRAME_STEP_TEN + FRAME_STEP_ONE;

pub(crate) const REQUEST_EVENT_COUNT_THREE: usize = FRAME_STEP_THREE as usize;

pub(crate) const CLICK_EVENT_COUNT_THREE: usize = REQUEST_EVENT_COUNT_THREE;

pub(crate) const KUC_FRAME_STEP_ONE: u64 = FRAME_STEP_ONE;

pub(crate) const KUC_TEXT_SELECTION_FRAME_START: u64 = FRAME_STEP_FIVE;

pub(crate) const KUC_TEXT_SELECTION_FRAME_SECOND: u64 = FRAME_STEP_SIX;

pub(crate) const KUC_TEXT_SELECTION_FRAME_THIRD: u64 = FRAME_STEP_SEVEN;

pub(crate) const KUC_TEXT_SELECTION_FRAME_FOURTH: u64 = FRAME_STEP_EIGHT;

pub(crate) const KUC_TEXT_SELECTION_FRAME_FIFTH: u64 = FRAME_STEP_NINE;

pub(crate) const KUC_SEARCH_TRACE_FRAME_QUERY: u64 = FRAME_STEP_ONE;

pub(crate) const KUC_SEARCH_TRACE_FRAME_FOCUS: u64 = FRAME_STEP_TWO;

pub(crate) const KUC_SEARCH_TRACE_FRAME_PREEDIT: u64 = FRAME_STEP_THREE;

pub(crate) const KUC_SEARCH_TRACE_FRAME_COMMIT: u64 = FRAME_STEP_FOUR;

pub(crate) const KUC_SEARCH_TRACE_FRAME_NEXT: u64 = FRAME_STEP_FIVE;

pub(crate) const KUC_SEARCH_TRACE_FRAME_PREVIOUS: u64 = FRAME_STEP_SIX;

pub(crate) const KUC_SEARCH_TRACE_FRAME_CLOSE: u64 = FRAME_STEP_SEVEN;

pub(crate) const KUC_SEARCH_TRACE_FRAME_VERIFY: u64 = FRAME_STEP_EIGHT;

pub(crate) const ONE_F32: f32 = 1.0;

pub(crate) const TWO_F32: f32 = ONE_F32 + ONE_F32;

pub(crate) const THREE_F32: f32 = TWO_F32 + ONE_F32;

pub(crate) const FIVE_F32: f32 = TWO_F32 + THREE_F32;

pub(crate) const TEXT_SELECTION_START_X: f32 = ONE_F32;

pub(crate) const TEXT_SELECTION_MID_X: f32 = THREE_F32;

pub(crate) const TEXT_SELECTION_END_X: f32 = FIVE_F32;

pub(crate) const TEXT_SELECTION_Y: f32 = ZERO_F32;

pub(crate) const CLICK_FRAME_SOURCE: u64 = FRAME_STEP_TEN;

pub(crate) const CLICK_FRAME_PRESS: u64 = FRAME_STEP_ELEVEN;

pub(crate) const CLICK_FRAME_RELEASE: u64 = FRAME_STEP_TEN + FRAME_STEP_TWO;

pub(crate) const KUC_LOCATOR_REQUEST_REVISION: u64 = FRAME_STEP_FOUR;

pub(crate) const KUC_LOCATOR_OWNER_FRAME: u64 = FRAME_STEP_NINE;

pub(crate) const KUC_LOCATOR_STALE_FRAME: u64 = FRAME_STEP_EIGHT;

pub(crate) const TEST_BOUNDS_SIZE_PX: u32 = 10;

#[path = "common/locator_continue_geometry.rs"]
mod locator_continue_geometry;
pub(crate) use locator_continue_geometry::{
    click_geometry_locator, click_selector, evidence_for_toolbar_match, locator,
    locator_for_continue, search_locator_for_continue, search_text_geometry_points, target,
    text_selection_locator_for_continue,
};
