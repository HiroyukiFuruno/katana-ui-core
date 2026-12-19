use super::action::{
    TextSurfaceAction, TextSurfaceActionOutcome, TextSurfaceClipboardOperation, TextSurfaceEvent,
    TextSurfaceHistoryOperation,
};

use super::frame::TextSurfaceFrameInput;

use super::frame_record::TextSurfaceFrameRecord;

use super::layout_model::TextSurfaceLayout;

use super::props::TextSurfaceProps;

use super::state::TextSurfaceState;

use super::surface_model::TextSurface;

use crate::atom::{TextAreaAction, TextAreaActionOutcome, TextAreaKeyChord};

use crate::component::ComponentAction;

use crate::interaction::UiAction;

#[path = "surface/apply_request_activate.rs"]
mod apply_request_activate;

#[path = "surface/apply_area_text.rs"]
mod apply_area_text;
