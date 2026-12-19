use katana_ui_core::atom::Text;

use katana_ui_core::component::ComponentAction;

use katana_ui_core::event::UiEvent;

use katana_ui_core::interaction::{UiAction, UiActionSource};

use katana_ui_core::layout::{
    Alignment, Length, OverflowBehavior, SplitPane, SplitPaneAction, SplitPaneAxis, SplitPaneEvent,
    SplitPaneOptions, SplitPaneResizeMode, SplitPaneResizeSource,
};

use katana_ui_core::render_model::{
    UiAlignItems, UiDimension, UiDisplay, UiJustifyContent, UiLayoutAxis, UiNodeKind, UiOverflow,
    UiSplitPaneAxis, UiSplitPaneResizeMode, UiStateId, UiTree,
};

#[path = "split_pane_contract/pane_split_modes.rs"]
mod pane_split_modes;

#[path = "split_pane_contract/pane_split_lifecycle.rs"]
mod pane_split_lifecycle;

#[path = "split_pane_contract/pane_split_first.rs"]
mod pane_split_first;
