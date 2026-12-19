use crate::interaction::{UiAction, UiActionSource};

use crate::layout::SplitPaneResizeSource;

use crate::render_model::{UiRect, UiScrollbarVisibility, UiStateId};

#[path = "molecule_action_builders/scroll_code_diff.rs"]
mod scroll_code_diff;

#[path = "molecule_action_builders/pane_split_toggle.rs"]
mod pane_split_toggle;
