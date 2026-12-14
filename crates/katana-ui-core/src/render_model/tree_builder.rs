use super::{
    UiButtonProps, UiColorPickerProps, UiColorSwatchProps, UiCommandResultProps,
    UiContextMenuProps, UiDisclosureProps, UiFormFieldProps, UiGridProps, UiIconProps,
    UiImageSurfaceProps, UiInteractionState, UiLoadingProps, UiModalProps, UiNode, UiPanelProps,
    UiPopoverProps, UiScrollAreaProps, UiSearchControlProps, UiShortcutProps, UiSize,
    UiSkeletonProps, UiSplitPaneProps, UiStatusProps, UiTextAreaProps, UiTextEntryProps,
    UiTextProps, UiTone, UiTreeProps, UiVariant, UiVisualRole,
};
use crate::theme::ThemeSnapshot;

impl UiNode {
    /// hover surface の描画だけを指定高さまで拡張し、layout と hit 領域から独立させます。
    #[must_use]
    pub fn hover_paint_height(mut self, value: u16) -> Self {
        self.hover_paint_height = value;
        self
    }

    /// 同一 node の hit 領域を左へ拡張し、描画原点から独立させます。
    #[must_use]
    pub fn hit_outset_left(mut self, value: u16) -> Self {
        self.hit_outset_left = value;
        self
    }

    #[must_use]
    pub fn interaction(mut self, value: UiInteractionState) -> Self {
        self.props.interaction = value;
        self
    }

    #[must_use]
    pub fn surface_control_target_id(mut self, value: impl Into<String>) -> Self {
        self.props.interaction.surface_control_target_id = value.into();
        self
    }

    #[must_use]
    pub fn theme(mut self, value: &ThemeSnapshot) -> Self {
        self.props.theme_id = value.id.as_str().to_string();
        self
    }

    #[must_use]
    pub fn theme_id(mut self, value: impl Into<String>) -> Self {
        self.props.theme_id = value.into();
        self
    }

    #[must_use]
    pub fn font_role(mut self, value: impl Into<String>) -> Self {
        self.props.font_role = value.into();
        self
    }

    #[must_use]
    pub fn visual_role(mut self, value: UiVisualRole) -> Self {
        self.props.visual_role = value;
        self
    }

    #[must_use]
    pub fn variant(mut self, value: UiVariant) -> Self {
        self.props.variant = value;
        self
    }

    #[must_use]
    pub fn tone(mut self, value: UiTone) -> Self {
        self.props.tone = value;
        self
    }

    #[must_use]
    pub fn size(mut self, value: UiSize) -> Self {
        self.props.size = value;
        self
    }

    #[must_use]
    pub fn loading(mut self, value: bool) -> Self {
        self.props.loading = value;
        self
    }

    #[must_use]
    pub fn readonly(mut self, value: bool) -> Self {
        self.props.readonly = value;
        self
    }

    #[must_use]
    pub fn invalid(mut self, value: bool) -> Self {
        self.props.invalid = value;
        self
    }

    #[must_use]
    pub fn placeholder(mut self, value: impl Into<String>) -> Self {
        self.props.placeholder = value.into();
        self
    }

    #[must_use]
    pub fn checked(mut self, value: bool) -> Self {
        self.props.checked = value;
        self
    }

    #[must_use]
    pub fn progress(mut self, determinate: bool, percent: u8) -> Self {
        self.props.determinate = determinate;
        self.props.progress_percent = percent;
        self
    }

    #[must_use]
    pub fn severity(mut self, value: UiTone) -> Self {
        self.props.severity = value;
        self
    }

    #[must_use]
    pub fn text(mut self, value: UiTextProps) -> Self {
        self.props.text = value;
        self
    }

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
    pub fn image_surface(mut self, value: UiImageSurfaceProps) -> Self {
        self.props.image_surface = value;
        self
    }

    #[must_use]
    pub fn search_control(mut self, value: UiSearchControlProps) -> Self {
        self.props.search_control = value;
        self
    }

    #[must_use]
    pub fn text_entry(mut self, value: UiTextEntryProps) -> Self {
        self.props.text_entry = value;
        self
    }

    #[must_use]
    pub fn text_area(mut self, value: UiTextAreaProps) -> Self {
        self.props.text_area = value;
        self
    }

    #[must_use]
    pub fn status(mut self, value: UiStatusProps) -> Self {
        self.props.status = value;
        self
    }

    #[must_use]
    pub fn loading_indicator(mut self, value: UiLoadingProps) -> Self {
        self.props.loading_indicator = value;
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
    pub fn context_menu(mut self, value: UiContextMenuProps) -> Self {
        self.props.context_menu = value;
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
