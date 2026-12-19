use crate::interaction::{
    ColorDragAction, ProgressAction, RgbaActionValue, UiAction, UiActionSource,
};

use crate::render_model::UiStateId;

#[path = "action_builders/selected_open_toggle.rs"]
mod selected_open_toggle;

#[path = "action_builders/value_changed_press.rs"]
mod value_changed_press;
