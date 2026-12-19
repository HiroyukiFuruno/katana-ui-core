use katana_ui_core::atom::{
    Badge, Button, Checkbox, ColorSwatch, Divider, Icon, Input, KeyCap, LoadingDots, ProgressBar,
    Radio, SlideControl, Spacer, Spinner, SvgButton, Text, TextArea, Toggle,
};

use katana_ui_core::render_model::{
    UiAlignItems, UiAnimationState, UiBorder, UiCommonProps, UiCursor, UiDimension,
    UiDismissAction, UiDisplay, UiEdgeInsets, UiHostActionSpec, UiIconProps, UiJustifyContent,
    UiNode, UiNodeKind, UiPointerEvents, UiPosition, UiProgressMode, UiSize, UiSlotPlacement,
    UiSvgPaintPolicy, UiTone, UiVariant, UiVisualRole, UiZIndex,
};

const SEARCH_ICON_SVG: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"16\" height=\"16\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"#FFFFFF\" stroke-width=\"1.5\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><circle cx=\"7\" cy=\"7\" r=\"4\"/><line x1=\"10\" y1=\"10\" x2=\"14\" y2=\"14\"/></svg>";

const CLEAR_ICON_SVG: &str = "<svg viewBox=\"0 0 16 16\"><path d=\"M4 4l8 8M12 4l-8 8\"/></svg>";

#[test]
fn atom_builder_exposes_the_complete_neutral_host_contract() {
    let node = UiNode::from(
        Button::new("Run")
            .theme_slot("primary")
            .visible(false)
            .width(UiDimension::Fill)
            .height(UiDimension::px(36))
            .display(UiDisplay::Inline)
            .position(UiPosition::Sticky)
            .tab_index(2)
            .z_index(UiZIndex::value(9))
            .cursor(UiCursor::Move)
            .pointer_events(UiPointerEvents::None)
            .host_action(UiHostActionSpec::command("run", "Run"))
            .command_action("stop", "Stop")
            .surface_control_action("zoom", "Zoom", "preview")
            .task_control_action("Retry", "task-7", 7)
            .selectable(true)
            .selected(true)
            .value("running")
            .font_role("button")
            .visual_role(UiVisualRole::Control)
            .variant(UiVariant::Outline)
            .tone(UiTone::Warning)
            .size(UiSize::Small)
            .loading(true)
            .readonly(true),
    );

    assert!(!node.props().common.visible);
    assert_eq!(UiDimension::Fill, node.props().common.width);
    assert_eq!(UiDisplay::Inline, node.props().common.display);
    assert_eq!(UiPosition::Sticky, node.props().common.position);
    assert_eq!(Some(2), node.props().common.tab_index);
    assert_eq!(UiZIndex::value(9), node.props().common.z_index);
    assert_eq!(UiCursor::Move, node.props().common.cursor);
    assert_eq!(UiPointerEvents::None, node.props().common.pointer_events);
    assert_eq!(4, node.props().common.host_actions.len());
    assert!(node.props().common.selectable);
    assert!(node.props().checked);
    assert_eq!("running", node.props().interaction.value);
    assert_eq!("button", node.props().font_role);
    assert_eq!(UiVisualRole::Control, node.props().visual_role);
    assert_eq!(UiVariant::Outline, node.props().variant);
    assert_eq!(UiTone::Warning, node.props().tone);
    assert!(node.props().loading);
    assert!(node.props().readonly);
}

#[test]
fn ui_node_builder_projects_surface_control_target_and_multiple_style_classes() {
    let node = UiNode::new(UiNodeKind::Button, "Run")
        .surface_control_target_id("preview")
        .style_classes(["compact".to_string(), "selected".to_string()]);

    assert_eq!(
        "preview",
        node.props().interaction.surface_control_target_id
    );
    assert_eq!(
        vec!["compact".to_string(), "selected".to_string()],
        node.props().style_classes
    );
}

#[test]
fn atoms_share_common_layout_and_interaction_props() {
    let common = UiCommonProps::default()
        .visible(false)
        .width(UiDimension::percent(100))
        .height(UiDimension::px(40))
        .border(UiBorder::solid(1, 4, "control.border"))
        .padding(UiEdgeInsets::axis(UiDimension::px(12), UiDimension::px(8)))
        .display(UiDisplay::Flex)
        .position(UiPosition::Relative)
        .align_items(UiAlignItems::Center)
        .justify_content(UiJustifyContent::Start)
        .tab_index(0)
        .z_index(UiZIndex::token("popover"))
        .cursor(UiCursor::Pointer)
        .pointer_events(UiPointerEvents::Auto)
        .selectable(true)
        .accessibility_label("Save command");
    let node = UiNode::from(
        Button::new("Save")
            .common(common)
            .disabled(true)
            .focusable(true),
    );

    assert!(!node.props().common.visible);
    assert!(node.props().common.disabled);
    assert!(node.props().common.focusable);
    assert!(node.props().common.selectable);
    assert_eq!(UiDimension::percent(100), node.props().common.width);
    assert_eq!(UiDimension::px(40), node.props().common.height);
    assert_eq!(
        UiBorder::solid(1, 4, "control.border"),
        node.props().common.border
    );
    assert_eq!(UiDisplay::Flex, node.props().common.display);
    assert_eq!(UiPosition::Relative, node.props().common.position);
    assert_eq!(Some(0), node.props().common.tab_index);
    assert_eq!(UiZIndex::token("popover"), node.props().common.z_index);
    assert_eq!(UiCursor::Pointer, node.props().common.cursor);
    assert_eq!(UiPointerEvents::Auto, node.props().common.pointer_events);
    assert_eq!("Save command", node.props().accessibility_label);
    assert!(node.props().disabled);
    assert!(node.props().focusable);
}

#[test]
fn structural_atom_props_do_not_need_style_classes() {
    let divider = UiNode::from(Divider::new("Section").theme_slot("separator.emphasis"));
    let slide = UiNode::from(
        SlideControl::new("Opacity")
            .value("0.8")
            .theme_slot("control.track"),
    );
    let spacer = UiNode::from(Spacer::new("Gap").theme_slot("layout.gap"));

    assert_eq!(UiNodeKind::Divider, divider.kind());
    assert_eq!(UiVisualRole::Separator, divider.props().visual_role);
    assert_eq!("separator.emphasis", divider.props().common.theme_slot);
    assert!(divider.props().style_classes.is_empty());
    assert_eq!(UiVisualRole::Control, slide.props().visual_role);
    assert_eq!("0.8", slide.props().interaction.value);
    assert_eq!("control.track", slide.props().common.theme_slot);
    assert_eq!("layout.gap", spacer.props().common.theme_slot);
}

#[path = "atom_props_contract/input_typed_icon.rs"]
mod input_typed_icon;

#[path = "atom_props_contract/props_typed_svg.rs"]
mod props_typed_svg;
