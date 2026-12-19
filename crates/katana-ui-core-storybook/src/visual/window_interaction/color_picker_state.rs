use super::color_picker_operation::ColorPickerAction;

use super::color_picker_update::ColorPickerUpdate;

use katana_ui_core::component::ComponentAction;

use katana_ui_core::interaction::{RgbaActionValue, UiAction};

use katana_ui_core::molecule::{ColorPicker, RgbaColor};

const EYEDROPPER_CALLBACK: &str = "storybook-eyedropper";

const DEFAULT_HUE: u16 = 214;

const DRAG_HUE: u16 = 226;

const DEFAULT_PANEL_SCALE_PERCENT: u16 = 75;

const FULL_PANEL_SCALE_PERCENT: u16 = 100;

const DEFAULT_VALUE: RgbaActionValue = RgbaActionValue::new(64, 128, 255, 204);

const DRAG_VALUE: RgbaActionValue = RgbaActionValue::new(72, 136, 240, 188);

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::visual) struct ColorPickerScreenState {
    value: RgbaActionValue,
    hue: u16,
    preview: bool,
    readonly: bool,
    disabled: bool,
    color_changed: bool,
    callback_action: &'static str,
    option_state: ColorPickerOptionState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::visual) struct ColorPickerOptionState {
    pub(in crate::visual) panel_open: bool,
    pub(in crate::visual) blending_multiply: bool,
    pub(in crate::visual) color_area_visible: bool,
    pub(in crate::visual) trigger_large: bool,
    pub(in crate::visual) title_customized: bool,
    pub(in crate::visual) rgba_mode: bool,
    pub(in crate::visual) panel_scale_percent: u16,
    pub(in crate::visual) trigger_border: bool,
}

#[path = "color_picker_state/apply_blocks_focus.rs"]
mod apply_blocks_focus;

#[path = "color_picker_state/apply_option_color.rs"]
mod apply_option_color;
