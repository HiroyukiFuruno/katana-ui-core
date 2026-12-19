use super::{
    CommandChromeArtifactFrame, CommandChromeSearchEvent, CommandChromeToolbarEvent, Deserialize,
    EguiCommandChromeFloatingArtifactFrame, EguiCommandChromeSearchArtifactFrame,
    EguiTextSurfaceFrameRecord, FloatingCommandToolbarEvent, Serialize, TextSurfaceEvent, UiRect,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EguiCommandChromeDrawLayer {
    PanelFill,
    PanelBorder,
    ActionFill,
    IconTexture,
    TextTexture,
    FocusRing,
    TooltipFill,
    TooltipTexture,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EguiCommandChromeActionFrame {
    pub action_id: String,
    pub bounds: UiRect,
    pub secondary_trigger_bounds: Option<UiRect>,
    pub primary_dropdown_trigger: bool,
    pub icon_raster_identity: Option<String>,
    pub label_raster_identity: Option<String>,
    pub disabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EguiCommandChromeDropdownItemFrame {
    pub item_id: String,
    pub bounds: UiRect,
    pub icon_raster_identity: Option<String>,
    pub label_raster_identity: String,
    pub disabled: bool,
    pub selected: bool,
    pub focused: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EguiCommandChromeDropdownFrame {
    pub action_id: String,
    pub trigger_bounds: UiRect,
    pub bounds: UiRect,
    pub items: Vec<EguiCommandChromeDropdownItemFrame>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EguiCommandChromeFrameRecord {
    pub bounds: UiRect,
    pub actions: Vec<EguiCommandChromeActionFrame>,
    pub dropdown: Option<EguiCommandChromeDropdownFrame>,
    pub hidden_item_ids: Vec<String>,
    pub focused_action_id: Option<String>,
    pub layers: Vec<EguiCommandChromeDrawLayer>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EguiCommandChromeOutput {
    pub record: EguiCommandChromeFrameRecord,
    pub events: Vec<CommandChromeToolbarEvent>,
    pub artifact: CommandChromeArtifactFrame,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EguiCommandChromeFloatingFrameRecord {
    pub surface_id: String,
    pub anchor_bounds: UiRect,
    pub panel_bounds: UiRect,
    pub toolbar: EguiCommandChromeFrameRecord,
    pub tooltip_bounds: Option<UiRect>,
    pub tooltip_raster_identity: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EguiCommandChromeFloatingOutput {
    pub record: Option<EguiCommandChromeFloatingFrameRecord>,
    pub events: Vec<FloatingCommandToolbarEvent>,
    pub artifact: Option<EguiCommandChromeFloatingArtifactFrame>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EguiCommandChromeSearchControlFrame {
    pub control_id: String,
    pub bounds: UiRect,
    pub raster_identity: String,
    pub disabled: bool,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EguiCommandChromeSearchFrameRecord {
    pub bounds: UiRect,
    pub query: EguiTextSurfaceFrameRecord,
    pub replace: Option<EguiTextSurfaceFrameRecord>,
    pub controls: Vec<EguiCommandChromeSearchControlFrame>,
    pub focused_target: Option<String>,
    pub layers: Vec<EguiCommandChromeDrawLayer>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EguiCommandChromeSearchOutput {
    pub record: EguiCommandChromeSearchFrameRecord,
    pub events: Vec<CommandChromeSearchEvent>,
    pub text_events: Vec<TextSurfaceEvent>,
    pub artifact: EguiCommandChromeSearchArtifactFrame,
}
