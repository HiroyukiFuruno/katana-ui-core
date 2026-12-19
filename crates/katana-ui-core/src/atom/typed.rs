use super::{Badge, Icon, Input, LoadingDots, ProgressBar, Spinner, SvgButton};

use crate::render_model::{
    UiAnimationState, UiClearActionSpec, UiIconProps, UiSlotPlacement, UiSlotSpec, UiSvgPaintPolicy,
};

macro_rules! svg_icon_atom {
    ($name:ident) => {
        impl $name {
            #[must_use]
            pub fn svg_source(mut self, value: impl Into<String>) -> Self {
                self.state.icon.svg_source = value.into();
                self
            }

            #[must_use]
            pub fn svg_icon(mut self, value: UiIconProps) -> Self {
                self.state.icon = value;
                self
            }

            #[must_use]
            pub fn icon_view_box(mut self, value: impl Into<String>) -> Self {
                self.state.icon.view_box = value.into();
                self
            }

            #[must_use]
            pub fn icon_path_summary(mut self, value: impl Into<String>) -> Self {
                self.state.icon.path_summary = value.into();
                self
            }

            #[must_use]
            pub fn icon_paint_policy(mut self, value: UiSvgPaintPolicy) -> Self {
                self.state.icon.paint_policy = value;
                self
            }

            #[must_use]
            pub fn icon_role(mut self, value: impl Into<String>) -> Self {
                self.state.icon.role = value.into();
                self
            }

            #[must_use]
            pub fn icon_color_token(mut self, value: impl Into<String>) -> Self {
                self.state.icon.color_token = value.into();
                self
            }

            #[must_use]
            pub fn icon_theme_token(mut self, value: impl Into<String>) -> Self {
                self.state.icon.theme_token = value.into();
                self
            }
        }
    };
}

svg_icon_atom!(Icon);

svg_icon_atom!(SvgButton);

macro_rules! loading_atom {
    ($name:ident) => {
        impl $name {
            #[must_use]
            pub fn animation_state(mut self, value: UiAnimationState) -> Self {
                self.state.loading_indicator.animation_state = value;
                self
            }

            #[must_use]
            pub fn loading_label(mut self, value: impl Into<String>) -> Self {
                self.state.loading_indicator.label = value.into();
                self
            }

            #[must_use]
            pub fn speed_ms(mut self, value: u16) -> Self {
                self.state.loading_indicator.speed_ms = value;
                self
            }

            #[must_use]
            pub fn dot_count(mut self, value: u8) -> Self {
                self.state.loading_indicator.dot_count = value;
                self
            }

            #[must_use]
            pub fn reduced_motion(mut self, value: bool) -> Self {
                self.state.loading_indicator.reduced_motion = value;
                self.state.interaction.reduced_motion = value;
                self
            }
        }
    };
}

loading_atom!(LoadingDots);

loading_atom!(ProgressBar);

loading_atom!(Spinner);

#[path = "typed/input.rs"]
mod input;
