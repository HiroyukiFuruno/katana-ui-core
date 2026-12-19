use super::{
    TextSurface, TextSurfaceAction, TextSurfaceActionOutcome, TextSurfaceEvent,
    TextSurfaceFrameRecord, TextSurfaceGraphemeBox, TextSurfaceGutter, TextSurfaceGutterRow,
    TextSurfaceLayout, TextSurfaceProps, TextSurfaceViewport,
};
use crate::atom::TextArea;
use crate::render_model::UiIconProps;
use crate::render_model::{UiRect, UiTextSpan};

const VIEWPORT_WIDTH: u32 = 640;
const VIEWPORT_HEIGHT: u32 = 320;
const GUTTER_WIDTH: u32 = 24;
const TEXT_ORIGIN_X: i32 = 24;
const GRAPHEME_WIDTH: u32 = 10;
const LINE_HEIGHT: u32 = 20;

#[cfg(test)]
#[path = "gutter_tests/tests.rs"]
mod tests;
