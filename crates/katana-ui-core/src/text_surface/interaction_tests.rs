use super::{
    TextSurface, TextSurfaceAction, TextSurfaceEvent, TextSurfaceGraphemeBox, TextSurfaceLayout,
    TextSurfaceLayoutAction, TextSurfacePoint, TextSurfaceProps, TextSurfaceViewport,
};

use crate::atom::{
    TextArea, TextAreaAction, TextAreaCompositionPhase, TextAreaEvent, TextAreaKeyChord,
};

use crate::render_model::{UiRect, UiTextSpan};

use crate::text_selection::UiTextSelectionRange;

const VIEWPORT_WIDTH: u32 = 320;

const VIEWPORT_HEIGHT: u32 = 120;

const GRAPHEME_WIDTH: u32 = 12;

const LINE_HEIGHT: u32 = 20;

const GRAPHEME_COUNT: u32 = 4;

#[path = "interaction_tests/text_contract_scroll.rs"]
mod text_contract_scroll;

#[path = "interaction_tests/layout_grapheme_without.rs"]
mod layout_grapheme_without;
use layout_grapheme_without::{layout, surface};
