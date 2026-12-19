use super::{
    UiButtonProps, UiColorPickerProps, UiColorSwatchProps, UiCommandResultProps, UiDisclosureProps,
    UiFormFieldProps, UiGridProps, UiIconProps, UiModalProps, UiNode, UiPanelProps, UiPopoverProps,
    UiScrollAreaProps, UiShortcutProps, UiSkeletonProps, UiSplitPaneProps, UiStatusProps,
    UiTreeProps,
};

impl UiNode {
    #[must_use]
    pub fn button(mut self, value: UiButtonProps) -> Self {
        self.props.button = value;
        self
    }

    #[must_use]
    pub fn color_swatch(mut self, value: UiColorSwatchProps) -> Self {
        self.props.color_swatch = value;
        self
    }

    #[must_use]
    pub fn color_picker(mut self, value: UiColorPickerProps) -> Self {
        self.props.color_picker = value;
        self
    }

    #[must_use]
    pub fn command_result(mut self, value: UiCommandResultProps) -> Self {
        self.props.command_result = value;
        self
    }

    #[must_use]
    pub fn form_field(mut self, value: UiFormFieldProps) -> Self {
        self.props.form_field = value;
        self
    }

    #[must_use]
    pub fn shortcut(mut self, value: UiShortcutProps) -> Self {
        self.props.shortcut = value;
        self
    }

    #[must_use]
    pub fn status(mut self, value: UiStatusProps) -> Self {
        self.props.status = value;
        self
    }

    #[must_use]
    pub fn skeleton(mut self, value: UiSkeletonProps) -> Self {
        self.props.skeleton = value;
        self
    }

    #[must_use]
    pub fn disclosure(mut self, value: UiDisclosureProps) -> Self {
        self.props.disclosure = value;
        self
    }

    #[must_use]
    pub fn icon(mut self, value: UiIconProps) -> Self {
        self.props.icon = value;
        self
    }

    #[must_use]
    pub fn panel(mut self, value: UiPanelProps) -> Self {
        self.props.panel = value;
        self
    }

    #[must_use]
    pub fn tree(mut self, value: UiTreeProps) -> Self {
        self.props.tree = value;
        self
    }

    #[must_use]
    pub fn grid(mut self, value: UiGridProps) -> Self {
        self.props.grid = value;
        self
    }

    #[must_use]
    pub fn scroll_area(mut self, value: UiScrollAreaProps) -> Self {
        self.props.scroll_area = value;
        self
    }

    #[must_use]
    pub fn split_pane(mut self, value: UiSplitPaneProps) -> Self {
        self.props.split_pane = value;
        self
    }

    #[must_use]
    pub fn modal(mut self, value: UiModalProps) -> Self {
        self.props.modal = value;
        self
    }

    #[must_use]
    pub fn popover(mut self, value: UiPopoverProps) -> Self {
        self.props.popover = value;
        self
    }

    #[must_use]
    pub fn style_class(mut self, value: impl Into<String>) -> Self {
        self.props.style_classes.push(value.into());
        self
    }

    #[must_use]
    pub fn style_classes(mut self, values: impl IntoIterator<Item = String>) -> Self {
        self.props.style_classes.extend(values);
        self
    }

    #[must_use]
    pub fn child(mut self, child: impl Into<UiNode>) -> Self {
        self.children.push(child.into());
        self
    }
}
