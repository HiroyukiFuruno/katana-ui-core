use super::common_types::{
    UiAlignItems, UiBorder, UiCursor, UiDimension, UiDisplay, UiEdgeInsets, UiJustifyContent,
    UiLayoutAxis, UiOverflow, UiPointerEvents, UiPosition, UiZIndex,
};

use super::{UiHostActionSpec, UiInteractivePreset};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiCommonProps {
    pub visible: bool,
    pub disabled: bool,
    pub focusable: bool,
    pub selectable: bool,
    pub width: UiDimension,
    pub height: UiDimension,
    pub min_width: UiDimension,
    pub max_width: UiDimension,
    pub min_height: UiDimension,
    pub max_height: UiDimension,
    pub border: UiBorder,
    pub hover_border: UiBorder,
    pub padding: UiEdgeInsets,
    pub margin: UiEdgeInsets,
    /// Card の子要素の追加インデント（px）。None は従来の16px、Some(0) は無効。
    /// padding はこの値とは別に加算されます。他の node kind には適用しません。
    #[serde(default)]
    pub child_indent: Option<u16>,
    pub display: UiDisplay,
    pub layout_axis: UiLayoutAxis,
    pub gap: UiDimension,
    pub overflow: UiOverflow,
    pub position: UiPosition,
    pub align_items: UiAlignItems,
    pub justify_content: UiJustifyContent,
    pub tab_index: Option<i16>,
    pub z_index: UiZIndex,
    pub cursor: UiCursor,
    pub pointer_events: UiPointerEvents,
    pub accessibility_label: String,
    pub theme_slot: String,
    pub semantic_node_id: String,
    pub host_actions: Vec<UiHostActionSpec>,
}

#[path = "common/selectable.rs"]
mod selectable;

#[path = "common/border_index.rs"]
mod border_index;
