use super::{TextAreaCompositionPhase, TextAreaCompositionState, TextAreaSelection};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextAreaKey {
    Enter,
    Tab,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextAreaKeyChord {
    pub key: TextAreaKey,
    pub shift: bool,
    pub primary_modifier: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextAreaCaretMove {
    PreviousGrapheme,
    NextGrapheme,
    Start,
    End,
    To(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextAreaResizeDelta {
    pub width_delta: u16,
    pub height_delta: u16,
}

impl TextAreaResizeDelta {
    #[must_use]
    pub const fn new(width_delta: u16, height_delta: u16) -> Self {
        Self {
            width_delta,
            height_delta,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextAreaAction {
    Type(String),
    Submit,
    InsertNewline,
    Clear,
    MoveCaret(TextAreaCaretMove),
    Select(TextAreaSelection),
    ImeComposition(TextAreaCompositionState),
    ImeCommit(String),
    DeleteBackward,
    DeleteForward,
    Resize(TextAreaResizeDelta),
}

impl TextAreaAction {
    #[must_use]
    pub fn composition(
        phase: TextAreaCompositionPhase,
        preedit: impl Into<String>,
        caret: usize,
    ) -> Self {
        Self::ImeComposition(TextAreaCompositionState::new(phase, preedit, caret))
    }
    #[must_use]
    pub fn ime_commit(value: impl Into<String>) -> Self {
        Self::ImeCommit(value.into())
    }
    #[must_use]
    pub const fn resize(width_delta: u16, height_delta: u16) -> Self {
        Self::Resize(TextAreaResizeDelta::new(width_delta, height_delta))
    }
}
