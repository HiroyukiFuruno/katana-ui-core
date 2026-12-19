use super::{
    AttachmentChipAction, AttachmentChipEvent, AttachmentKind, AttachmentMeta, AttachmentProgress,
    AttachmentStatus, AttachmentThumbnail,
};

use crate::atom::{Button, Chip, ChipAction, ChipTone, ChipVariant};

use crate::render_model::{UiInteractionState, UiNode, UiNodeKind, UiStateId};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttachmentChip {
    chip: Chip,
    kind: AttachmentKind,
    name: String,
    meta: AttachmentMeta,
    icon: String,
    thumbnail: Option<AttachmentThumbnail>,
    progress: Option<AttachmentProgress>,
    status: AttachmentStatus,
    retry_action_label: String,
    callback_log: Vec<AttachmentChipEvent>,
}

#[path = "model/record_event.rs"]
mod record_event;

#[path = "model/status_retry_action.rs"]
mod status_retry_action;
