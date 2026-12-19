use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiDimension {
    #[default]
    Auto,
    Px(u16),
    Percent(u16),
    Fill,
    FitContent,
    Token(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiEdgeInsets {
    pub top: UiDimension,
    pub right: UiDimension,
    pub bottom: UiDimension,
    pub left: UiDimension,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiBorder {
    pub visible: bool,
    pub width_px: u16,
    pub radius_px: u16,
    pub color_token: String,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiDisplay {
    #[default]
    Block,
    Inline,
    Flex,
    Grid,
    Contents,
    None,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiLayoutAxis {
    #[default]
    Unspecified,
    Horizontal,
    Vertical,
    Both,
    Overlay,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiOverflow {
    #[default]
    Visible,
    Hidden,
    Scroll,
    Auto,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiPosition {
    #[default]
    Static,
    Relative,
    Absolute,
    Fixed,
    Sticky,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiAlignItems {
    Start,
    #[default]
    Center,
    End,
    Stretch,
    Baseline,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiJustifyContent {
    #[default]
    Start,
    Center,
    End,
    Stretch,
    SpaceBetween,
    SpaceAround,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiCursor {
    #[default]
    Default,
    Pointer,
    Text,
    Move,
    Grab,
    Resize,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiPointerEvents {
    #[default]
    Auto,
    None,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiZIndex {
    #[default]
    Auto,
    Value(i32),
    Token(String),
}

#[path = "common_types/ui_edge_insets.rs"]
mod ui_edge_insets;
