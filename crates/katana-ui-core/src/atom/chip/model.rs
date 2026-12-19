use super::{ChipEvent, ChipSize, ChipTone, ChipVariant};

use crate::render_model::{
    UiInteractionState, UiNode, UiNodeKind, UiSize, UiStateId, UiTone, UiVariant,
};

use serde::{Deserialize, Serialize};

use std::sync::atomic::{AtomicU64, Ordering};

static CHIP_SEQUENCE: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chip {
    pub(super) label: String,
    pub(super) state_id: UiStateId,
    pub(super) leading_icon: Option<String>,
    pub(super) trailing_icon: Option<String>,
    pub(super) tone: ChipTone,
    pub(super) variant: ChipVariant,
    pub(super) size: ChipSize,
    pub(super) interactive: bool,
    pub(super) selected: bool,
    pub(super) disabled: bool,
    pub(super) dismissible: bool,
    pub(super) accessibility_label: String,
    pub(super) focused: bool,
    pub(super) callback_log: Vec<ChipEvent>,
}

impl From<Chip> for UiNode {
    fn from(value: Chip) -> Self {
        let interaction = value.interaction_state();
        let tone = value.tone;
        let variant = value.variant;
        let size = value.size;
        let disabled = value.disabled;
        let focusable = value.interactive || value.dismissible;
        let selected = value.selected;
        UiNode::from_state(UiNodeKind::Chip, value.label, value.state_id)
            .tone(tone.into())
            .variant(variant.into())
            .size(size.into())
            .disabled(disabled)
            .focusable(focusable)
            .accessibility_label(value.accessibility_label)
            .checked(selected)
            .interaction(interaction)
    }
}

impl From<ChipTone> for UiTone {
    fn from(value: ChipTone) -> Self {
        match value {
            ChipTone::Neutral | ChipTone::Muted => Self::Neutral,
            ChipTone::Accent => Self::Accent,
            ChipTone::Success => Self::Success,
            ChipTone::Warning => Self::Warning,
            ChipTone::Danger => Self::Danger,
        }
    }
}

impl From<ChipVariant> for UiVariant {
    fn from(value: ChipVariant) -> Self {
        match value {
            ChipVariant::Solid => Self::Filled,
            ChipVariant::Soft => Self::Plain,
            ChipVariant::Outline => Self::Outline,
            ChipVariant::Ghost => Self::Text,
        }
    }
}

impl From<ChipSize> for UiSize {
    fn from(value: ChipSize) -> Self {
        match value {
            ChipSize::Compact => Self::Small,
            ChipSize::Default => Self::Medium,
            ChipSize::Large => Self::Large,
        }
    }
}

#[path = "model/value_icon_label.rs"]
mod value_icon_label;
