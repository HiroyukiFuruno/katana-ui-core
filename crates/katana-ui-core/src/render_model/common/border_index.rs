use super::{
    UiAlignItems, UiBorder, UiCommonProps, UiCursor, UiDimension, UiDisplay, UiEdgeInsets,
    UiJustifyContent, UiLayoutAxis, UiOverflow, UiPointerEvents, UiPosition, UiZIndex,
};

impl UiCommonProps {
    #[must_use]
    pub fn visible(mut self, value: bool) -> Self {
        self.visible = value;
        self
    }

    #[must_use]
    pub fn width(mut self, value: UiDimension) -> Self {
        self.width = value;
        self
    }

    #[must_use]
    pub fn height(mut self, value: UiDimension) -> Self {
        self.height = value;
        self
    }

    #[must_use]
    pub fn border(mut self, value: UiBorder) -> Self {
        self.border = value;
        self
    }

    #[must_use]
    pub fn hover_border(mut self, value: UiBorder) -> Self {
        self.hover_border = value;
        self
    }

    #[must_use]
    pub fn padding(mut self, value: UiEdgeInsets) -> Self {
        self.padding = value;
        self
    }

    /// Card の子要素の追加インデントをピクセル単位で指定します。
    #[must_use]
    pub fn child_indent(mut self, value: u16) -> Self {
        self.child_indent = Some(value);
        self
    }

    #[must_use]
    pub fn margin(mut self, value: UiEdgeInsets) -> Self {
        self.margin = value;
        self
    }

    #[must_use]
    pub fn display(mut self, value: UiDisplay) -> Self {
        self.display = value;
        self
    }

    #[must_use]
    pub fn layout_axis(mut self, value: UiLayoutAxis) -> Self {
        self.layout_axis = value;
        self
    }

    #[must_use]
    pub fn gap(mut self, value: UiDimension) -> Self {
        self.gap = value;
        self
    }

    #[must_use]
    pub fn overflow(mut self, value: UiOverflow) -> Self {
        self.overflow = value;
        self
    }

    #[must_use]
    pub fn position(mut self, value: UiPosition) -> Self {
        self.position = value;
        self
    }

    #[must_use]
    pub fn align_items(mut self, value: UiAlignItems) -> Self {
        self.align_items = value;
        self
    }

    #[must_use]
    pub fn justify_content(mut self, value: UiJustifyContent) -> Self {
        self.justify_content = value;
        self
    }

    #[must_use]
    pub fn tab_index(mut self, value: i16) -> Self {
        self.tab_index = Some(value);
        self
    }

    #[must_use]
    pub fn z_index(mut self, value: UiZIndex) -> Self {
        self.z_index = value;
        self
    }

    #[must_use]
    pub fn cursor(mut self, value: UiCursor) -> Self {
        self.cursor = value;
        self
    }

    #[must_use]
    pub fn pointer_events(mut self, value: UiPointerEvents) -> Self {
        self.pointer_events = value;
        self
    }
}

impl Default for UiCommonProps {
    fn default() -> Self {
        Self {
            visible: true,
            disabled: false,
            focusable: false,
            selectable: false,
            width: UiDimension::Auto,
            height: UiDimension::Auto,
            min_width: UiDimension::Auto,
            max_width: UiDimension::Auto,
            min_height: UiDimension::Auto,
            max_height: UiDimension::Auto,
            border: UiBorder::default(),
            hover_border: UiBorder::default(),
            padding: UiEdgeInsets::default(),
            margin: UiEdgeInsets::default(),
            child_indent: None,
            display: UiDisplay::Block,
            layout_axis: UiLayoutAxis::Unspecified,
            gap: UiDimension::Px(0),
            overflow: UiOverflow::Visible,
            position: UiPosition::Static,
            align_items: UiAlignItems::Center,
            justify_content: UiJustifyContent::Start,
            tab_index: None,
            z_index: UiZIndex::Auto,
            cursor: UiCursor::Default,
            pointer_events: UiPointerEvents::Auto,
            accessibility_label: String::new(),
            theme_slot: String::new(),
            semantic_node_id: String::new(),
            host_actions: Vec::new(),
        }
    }
}
