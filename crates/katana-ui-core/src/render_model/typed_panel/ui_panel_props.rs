use super::{UiPanelProps, UiRect, UiScrollbarModel, UiScrollbarPlacement, UiScrollbarVisibility};

impl UiPanelProps {
    #[must_use]
    pub fn active_panel(mut self, value: impl Into<String>) -> Self {
        self.active_panel = value.into();
        self
    }

    #[must_use]
    pub fn vertical_scroll(
        scroll_y: u32,
        viewport_height: u32,
        content_height: u32,
        visible: bool,
    ) -> Self {
        Self::default().with_vertical_scroll(scroll_y, viewport_height, content_height, visible)
    }

    #[must_use]
    pub fn horizontal_scroll(
        scroll_x: u32,
        viewport_width: u32,
        content_width: u32,
        visible: bool,
    ) -> Self {
        Self::default().with_horizontal_scroll(scroll_x, viewport_width, content_width, visible)
    }

    #[must_use]
    pub fn with_vertical_scroll(
        mut self,
        scroll_y: u32,
        viewport_height: u32,
        content_height: u32,
        visible: bool,
    ) -> Self {
        let max_scroll = content_height.saturating_sub(viewport_height);
        let scroll_y = scroll_y.min(max_scroll);
        let visible = visible && max_scroll > 0;
        self.scroll_y = scroll_y;
        self.viewport_height = viewport_height;
        self.content_height = content_height;
        self.vertical_scrollbar_visible = visible;
        self.vertical_scrollbar = UiScrollbarModel::new(
            if visible {
                UiScrollbarVisibility::Always
            } else {
                UiScrollbarVisibility::Hidden
            },
            UiScrollbarPlacement::Reserved,
            UiRect::new(0, 0, 0, viewport_height),
            UiRect::new(0, scroll_y as i32, 0, viewport_height.min(content_height)),
            scroll_y,
        );
        self
    }

    #[must_use]
    pub fn with_horizontal_scroll(
        mut self,
        scroll_x: u32,
        viewport_width: u32,
        content_width: u32,
        visible: bool,
    ) -> Self {
        let max_scroll = content_width.saturating_sub(viewport_width);
        let scroll_x = scroll_x.min(max_scroll);
        let visible = visible && max_scroll > 0;
        self.scroll_x = scroll_x;
        self.viewport_width = viewport_width;
        self.content_width = content_width;
        self.horizontal_scrollbar_visible = visible;
        self.horizontal_scrollbar = UiScrollbarModel::new(
            if visible {
                UiScrollbarVisibility::Always
            } else {
                UiScrollbarVisibility::Hidden
            },
            UiScrollbarPlacement::Reserved,
            UiRect::new(0, 0, viewport_width, 0),
            UiRect::new(scroll_x as i32, 0, viewport_width.min(content_width), 0),
            scroll_x,
        );
        self
    }

    #[must_use]
    pub fn scrollbar(mut self, value: UiScrollbarModel) -> Self {
        self.vertical_scrollbar_visible =
            !matches!(value.visibility, UiScrollbarVisibility::Hidden);
        self.scroll_y = value.offset;
        self.vertical_scrollbar = value;
        self
    }

    #[must_use]
    pub fn horizontal_scrollbar(mut self, value: UiScrollbarModel) -> Self {
        self.horizontal_scrollbar_visible =
            !matches!(value.visibility, UiScrollbarVisibility::Hidden);
        self.scroll_x = value.offset;
        self.horizontal_scrollbar = value;
        self
    }
}
