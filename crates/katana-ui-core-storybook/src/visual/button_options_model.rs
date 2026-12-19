use super::CONTROL_COUNT;

#[path = "button_options_values.rs"]
mod values;

pub(in crate::visual) use values::{
    StorybookButtonCommandMode, StorybookButtonHeightMode, StorybookButtonIconPosition,
    StorybookButtonLayoutPreset, StorybookButtonTabIndex, StorybookButtonWidthMode,
    StorybookButtonZIndex,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::visual) struct StorybookButtonOptions {
    pub(in crate::visual) visible: bool,
    pub(in crate::visual) disabled: bool,
    pub(in crate::visual) focusable: bool,
    pub(in crate::visual) border: bool,
    pub(in crate::visual) japanese_label: bool,
    pub(in crate::visual) width_mode: StorybookButtonWidthMode,
    pub(in crate::visual) height_mode: StorybookButtonHeightMode,
    pub(in crate::visual) tab_index: StorybookButtonTabIndex,
    pub(in crate::visual) z_index: StorybookButtonZIndex,
    pub(in crate::visual) command_mode: StorybookButtonCommandMode,
    pub(in crate::visual) keyboard_activation: bool,
    pub(in crate::visual) icon_position: StorybookButtonIconPosition,
    pub(in crate::visual) layout_preset: StorybookButtonLayoutPreset,
    pub(in crate::visual) external_svg_source: bool,
    pub(in crate::visual) aria_label: bool,
}

impl Default for StorybookButtonOptions {
    fn default() -> Self {
        Self {
            visible: true,
            disabled: false,
            focusable: true,
            border: true,
            japanese_label: false,
            width_mode: StorybookButtonWidthMode::Auto,
            height_mode: StorybookButtonHeightMode::Auto,
            tab_index: StorybookButtonTabIndex::Zero,
            z_index: StorybookButtonZIndex::Auto,
            command_mode: StorybookButtonCommandMode::Save,
            keyboard_activation: true,
            icon_position: StorybookButtonIconPosition::Leading,
            layout_preset: StorybookButtonLayoutPreset::Page,
            external_svg_source: false,
            aria_label: false,
        }
    }
}

impl StorybookButtonOptions {
    pub(in crate::visual) fn apply_contract_after(
        &mut self,
        control: StorybookButtonOptionControl,
    ) {
        match control {
            StorybookButtonOptionControl::Visible => self.visible = false,
            StorybookButtonOptionControl::Disabled => self.disabled = true,
            StorybookButtonOptionControl::Focusable => self.focusable = false,
            StorybookButtonOptionControl::Border => self.border = false,
            StorybookButtonOptionControl::Label => self.japanese_label = true,
            StorybookButtonOptionControl::Width => {
                self.width_mode = StorybookButtonWidthMode::Auto.next();
            }
            StorybookButtonOptionControl::Height => {
                self.height_mode = StorybookButtonHeightMode::Auto.next();
            }
            StorybookButtonOptionControl::TabIndex => {
                self.tab_index = StorybookButtonTabIndex::Zero.next();
            }
            StorybookButtonOptionControl::ZIndex => {
                self.z_index = StorybookButtonZIndex::Auto.next();
            }
            StorybookButtonOptionControl::Command => {
                self.command_mode = StorybookButtonCommandMode::Save.next();
            }
            StorybookButtonOptionControl::KeyboardActivation => {
                self.keyboard_activation = false;
            }
            StorybookButtonOptionControl::IconPosition => {
                self.icon_position = StorybookButtonIconPosition::Leading.next();
            }
            StorybookButtonOptionControl::LayoutPreset => {
                self.layout_preset = StorybookButtonLayoutPreset::Page.next();
            }
            StorybookButtonOptionControl::SvgSource => {
                self.external_svg_source = true;
            }
            StorybookButtonOptionControl::AriaLabel => {
                self.aria_label = true;
            }
        }
    }

    pub(in crate::visual) fn label(self, fallback: &'static str) -> &'static str {
        if self.japanese_label {
            "保存する"
        } else if matches!(self.command_mode, StorybookButtonCommandMode::Open) {
            "Open command"
        } else {
            fallback
        }
    }

    pub(in crate::visual) const fn icon_trailing(self) -> bool {
        matches!(self.icon_position, StorybookButtonIconPosition::Trailing)
    }

    pub(in crate::visual) const fn effective_preset_index(self, fallback: usize) -> usize {
        self.layout_preset.preset_index(fallback)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::visual) enum StorybookButtonOptionControl {
    Visible,
    Disabled,
    Focusable,
    Border,
    Label,
    Width,
    Height,
    TabIndex,
    ZIndex,
    Command,
    KeyboardActivation,
    IconPosition,
    LayoutPreset,
    SvgSource,
    AriaLabel,
}

#[cfg(test)]
#[path = "button_options_model/tests.rs"]
mod tests;

#[path = "button_options_model/state_index.rs"]
mod state_index;
