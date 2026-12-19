use super::EguiTextCommandSurfaceOutput;

use super::types::{
    KucInteractionLocator, KucInteractionRequestError, KucOpaqueInteractionRequest,
    KucOpaqueSearchTraceContinuation, KucOpaqueTextSelectionContinuation,
    KucSearchTraceContinuationError, KucTextSelectionContinuationError, SearchTracePhase,
    TextSelectionGeometry, TextSelectionPhase,
};

const SELECTION_MIN_WIDTH_PX: i32 = 24;

const SELECTION_EDGE_INSET_PX: f32 = 8.0;

const SELECTION_START_FRACTION: f32 = 0.25;

impl KucOpaqueSearchTraceContinuation {
    /// Applies the next KUC-owned search trace step exactly once.
    pub fn apply_to_raw_input_once(
        &mut self,
        input: &mut egui::RawInput,
    ) -> Result<(), KucSearchTraceContinuationError> {
        if self.applied {
            return Err(KucSearchTraceContinuationError::AlreadyApplied);
        }
        match &mut self.phase {
            SearchTracePhase::Focus(request)
            | SearchTracePhase::Next(request)
            | SearchTracePhase::Previous(request)
            | SearchTracePhase::Close(request) => request
                .apply_to_raw_input_once(input)
                .map_err(KucSearchTraceContinuationError::Request)?,
            SearchTracePhase::Preedit => {
                input.events.push(egui::Event::Ime(egui::ImeEvent::Preedit {
                    text: String::from("かな"),
                    active_range_chars: None,
                }))
            }
            SearchTracePhase::Commit => {
                input
                    .events
                    .push(egui::Event::Ime(egui::ImeEvent::Commit(String::from(
                        "入力 ⭐️",
                    ))))
            }
            SearchTracePhase::VerifyClosed => {}
        }
        self.applied = true;
        Ok(())
    }

    /// Advances this trace from the immediately following KUC root frame.
    pub fn advance(
        self,
        current: &KucInteractionLocator,
    ) -> Result<Option<Self>, KucSearchTraceContinuationError> {
        if !self.applied {
            return Err(KucSearchTraceContinuationError::NotApplied);
        }
        if current.root_identity != self.root_identity {
            return Err(KucSearchTraceContinuationError::RootMismatch);
        }
        if current.frame_serial != self.frame_serial.saturating_add(1) {
            return Err(KucSearchTraceContinuationError::FrameDiscontinuity);
        }
        let phase = match self.phase {
            SearchTracePhase::Focus(_) => {
                if !current.search_query_focused {
                    return Err(KucSearchTraceContinuationError::FocusNotEstablished);
                }
                SearchTracePhase::Preedit
            }
            SearchTracePhase::Preedit => SearchTracePhase::Commit,
            SearchTracePhase::Commit => {
                SearchTracePhase::Next(current.search_control_request("next")?)
            }
            SearchTracePhase::Next(_) => {
                SearchTracePhase::Previous(current.search_control_request("previous")?)
            }
            SearchTracePhase::Previous(_) => {
                SearchTracePhase::Close(current.search_control_request("close")?)
            }
            SearchTracePhase::Close(_) => SearchTracePhase::VerifyClosed,
            SearchTracePhase::VerifyClosed => {
                if current.search_visible {
                    return Err(KucSearchTraceContinuationError::CloseNotApplied);
                }
                return Ok(None);
            }
        };
        Ok(Some(Self {
            root_identity: self.root_identity,
            frame_serial: current.frame_serial,
            phase,
            applied: false,
        }))
    }
}

#[path = "continuations/kuc_opaque_selection.rs"]
mod kuc_opaque_selection;
