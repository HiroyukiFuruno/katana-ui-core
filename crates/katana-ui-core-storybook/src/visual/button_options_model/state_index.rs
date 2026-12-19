use super::{
    CONTROL_COUNT, StorybookButtonCommandMode, StorybookButtonHeightMode,
    StorybookButtonIconPosition, StorybookButtonLayoutPreset, StorybookButtonOptionControl,
    StorybookButtonOptions, StorybookButtonTabIndex, StorybookButtonWidthMode,
    StorybookButtonZIndex,
};

impl StorybookButtonOptionControl {
    pub(in crate::visual) const fn all() -> [Self; CONTROL_COUNT] {
        [
            Self::Visible,
            Self::Disabled,
            Self::Focusable,
            Self::Width,
            Self::Height,
            Self::Border,
            Self::Label,
            Self::TabIndex,
            Self::ZIndex,
            Self::Command,
            Self::KeyboardActivation,
            Self::IconPosition,
            Self::LayoutPreset,
            Self::SvgSource,
            Self::AriaLabel,
        ]
    }

    pub(in crate::visual) const fn setting_name(self) -> &'static str {
        match self {
            Self::Visible => "visible",
            Self::Disabled => "disabled",
            Self::Focusable => "focusable",
            Self::Border => "border",
            Self::Label => "label",
            Self::Width => "width",
            Self::Height => "height",
            Self::TabIndex => "tab-index",
            Self::ZIndex => "z-index",
            Self::Command => "button.command",
            Self::KeyboardActivation => "button.keyboard_activation",
            Self::IconPosition => "button.icon_position",
            Self::LayoutPreset => "button.layout_preset",
            Self::SvgSource => "button.svg_source",
            Self::AriaLabel => "button.aria_label",
        }
    }

    pub(in crate::visual) fn setting_value(self, options: StorybookButtonOptions) -> &'static str {
        match self {
            Self::Visible if options.visible => "true",
            Self::Visible => "false",
            Self::Disabled if options.disabled => "true",
            Self::Disabled => "false",
            Self::Focusable if options.focusable => "true",
            Self::Focusable => "false",
            Self::Border if options.border => "visible",
            Self::Border => "hidden",
            Self::Label if options.japanese_label => "保存する",
            Self::Label => "Save changes",
            Self::Width => options.width_mode.label(),
            Self::Height => options.height_mode.label(),
            Self::TabIndex => options.tab_index.label(),
            Self::ZIndex => options.z_index.label(),
            Self::Command => options.command_mode.label(),
            Self::KeyboardActivation if options.keyboard_activation => "true",
            Self::KeyboardActivation => "false",
            Self::IconPosition => options.icon_position.label(),
            Self::LayoutPreset => options.layout_preset.label(),
            Self::SvgSource if options.external_svg_source => "custom-svg",
            Self::SvgSource => "default-svg",
            Self::AriaLabel if options.aria_label => "Close panel",
            Self::AriaLabel => "Svg action",
        }
    }

    pub(in crate::visual) fn state_label(self, options: StorybookButtonOptions) -> &'static str {
        match self {
            Self::Visible if options.visible => "visible=true",
            Self::Visible => "visible=false",
            Self::Disabled if options.disabled => "disabled=true",
            Self::Disabled => "disabled=false",
            Self::Focusable if options.focusable => "focusable=true",
            Self::Focusable => "focusable=false",
            Self::Border if options.border => "border=true",
            Self::Border => "border=false",
            Self::Label if options.japanese_label => "label=ja",
            Self::Label => "label=en",
            Self::Width => width_state(options.width_mode),
            Self::Height => height_state(options.height_mode),
            Self::TabIndex => tab_index_state(options.tab_index),
            Self::ZIndex => z_index_state(options.z_index),
            Self::Command => command_state(options.command_mode),
            Self::KeyboardActivation if options.keyboard_activation => "keyboard=true",
            Self::KeyboardActivation => "keyboard=false",
            Self::IconPosition => icon_position_state(options.icon_position),
            Self::LayoutPreset => layout_preset_state(options.layout_preset),
            Self::SvgSource if options.external_svg_source => "svg_source=custom",
            Self::SvgSource => "svg_source=default",
            Self::AriaLabel if options.aria_label => "aria_label=custom",
            Self::AriaLabel => "aria_label=default",
        }
    }
}

pub(super) const fn width_state(width: StorybookButtonWidthMode) -> &'static str {
    match width {
        StorybookButtonWidthMode::Auto => "width=auto",
        StorybookButtonWidthMode::Px => "width=px",
        StorybookButtonWidthMode::Percent => "width=percent",
        StorybookButtonWidthMode::Fill => "width=fill",
    }
}

pub(super) const fn height_state(height: StorybookButtonHeightMode) -> &'static str {
    match height {
        StorybookButtonHeightMode::Auto => "height=auto",
        StorybookButtonHeightMode::Compact => "height=compact",
        StorybookButtonHeightMode::Tall => "height=tall",
    }
}

pub(super) const fn tab_index_state(tab_index: StorybookButtonTabIndex) -> &'static str {
    match tab_index {
        StorybookButtonTabIndex::Zero => "tab-index=0",
        StorybookButtonTabIndex::One => "tab-index=1",
        StorybookButtonTabIndex::Disabled => "tab-index=-1",
    }
}

pub(super) const fn z_index_state(z_index: StorybookButtonZIndex) -> &'static str {
    match z_index {
        StorybookButtonZIndex::Auto => "z-index=auto",
        StorybookButtonZIndex::Raised => "z-index=10",
        StorybookButtonZIndex::Overlay => "z-index=100",
    }
}

pub(super) const fn command_state(command: StorybookButtonCommandMode) -> &'static str {
    match command {
        StorybookButtonCommandMode::Save => "command=save",
        StorybookButtonCommandMode::Open => "command=open",
    }
}

pub(super) const fn icon_position_state(position: StorybookButtonIconPosition) -> &'static str {
    match position {
        StorybookButtonIconPosition::Leading => "icon=leading",
        StorybookButtonIconPosition::Trailing => "icon=trailing",
    }
}

pub(super) const fn layout_preset_state(layout: StorybookButtonLayoutPreset) -> &'static str {
    match layout {
        StorybookButtonLayoutPreset::Page => "layout=page",
        StorybookButtonLayoutPreset::Dense => "layout=dense",
    }
}
