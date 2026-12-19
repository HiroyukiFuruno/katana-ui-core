use super::{UiBorder, UiDimension, UiEdgeInsets, UiZIndex};

impl UiDimension {
    #[must_use]
    pub const fn px(value: u16) -> Self {
        Self::Px(value)
    }

    #[must_use]
    pub const fn percent(value: u16) -> Self {
        Self::Percent(value)
    }

    #[must_use]
    pub fn token(value: impl Into<String>) -> Self {
        Self::Token(value.into())
    }
}

impl UiEdgeInsets {
    #[must_use]
    pub fn all(value: UiDimension) -> Self {
        Self {
            top: value.clone(),
            right: value.clone(),
            bottom: value.clone(),
            left: value,
        }
    }

    #[must_use]
    pub fn axis(horizontal: UiDimension, vertical: UiDimension) -> Self {
        Self {
            top: vertical.clone(),
            right: horizontal.clone(),
            bottom: vertical,
            left: horizontal,
        }
    }
}

impl Default for UiEdgeInsets {
    fn default() -> Self {
        Self::all(UiDimension::Px(0))
    }
}

impl UiBorder {
    #[must_use]
    pub fn none() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn solid(width_px: u16, radius_px: u16, color_token: impl Into<String>) -> Self {
        Self {
            visible: true,
            width_px,
            radius_px,
            color_token: color_token.into(),
        }
    }

    #[must_use]
    pub fn visible(mut self, value: bool) -> Self {
        self.visible = value;
        self
    }

    #[must_use]
    pub fn radius_px(mut self, value: u16) -> Self {
        self.radius_px = value;
        self
    }

    #[must_use]
    pub fn color_token(mut self, value: impl Into<String>) -> Self {
        self.color_token = value.into();
        self
    }
}

impl UiZIndex {
    #[must_use]
    pub const fn value(value: i32) -> Self {
        Self::Value(value)
    }

    #[must_use]
    pub fn token(value: impl Into<String>) -> Self {
        Self::Token(value.into())
    }
}
