use super::{
    TextArea, TextAreaNewlineKey, TextAreaSubmitKey, TextAreaTabBehavior, TextAreaValidationError,
    TextAreaWrapPolicy,
};

use crate::render_model::{
    UiClearActionSpec, UiCommonProps, UiIconProps, UiSlotPlacement, UiSlotSpec, UiStateId,
    UiSvgPaintPolicy, UiVisualRole,
};

#[path = "builders/icon_trailing_slot.rs"]
mod icon_trailing_slot;

#[path = "builders/enabled_role_rows.rs"]
mod enabled_role_rows;
