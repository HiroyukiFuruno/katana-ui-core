use super::*;

#[test]
fn specialized_button_atoms_render_as_controls_by_default() {
    let svg_button = UiNode::from(SvgButton::new("Open"));
    let text_button = UiNode::from(TextButton::new("Cancel"));
    let icon_text_button = UiNode::from(IconTextButton::new("Open folder"));

    assert_eq!(UiVisualRole::Control, svg_button.props().visual_role);
    assert_eq!(UiVisualRole::Control, text_button.props().visual_role);
    assert_eq!(UiVisualRole::Control, icon_text_button.props().visual_role);
    assert_eq!(UiVariant::Icon, svg_button.props().variant);
    assert_eq!(UiVariant::Text, text_button.props().variant);
    assert_eq!(UiVariant::IconText, icon_text_button.props().variant);
}

#[test]
fn button_atom_variants_default_to_pointer_cursor() {
    let cases = [
        ("button", UiNode::from(Button::new("Save"))),
        ("text-button", UiNode::from(TextButton::new("Save"))),
        ("svg-button", UiNode::from(SvgButton::new("Search"))),
        (
            "icon-text-button",
            UiNode::from(IconTextButton::new("Search")),
        ),
    ];

    for (name, node) in cases {
        assert_eq!(UiCursor::Pointer, node.props().common.cursor, "{name}");
    }
}

#[test]
fn button_layout_uses_dto_as_the_customization_contract() {
    let default_button = UiNode::from(Button::new("Save"));
    let classic_button =
        UiNode::from(Button::new("Save").layout_preset(UiButtonLayoutPreset::Classic));
    let partial_override = UiNode::from(
        Button::new("Save").layout_from_preset(UiButtonLayoutPreset::Basic, |layout| {
            layout.with_padding(CUSTOM_PADDING_X, CUSTOM_PADDING_Y)
        }),
    );
    let full_override = UiNode::from(Button::new("Save").layout(custom_layout()));

    assert_eq!(
        UiButtonLayoutPreset::Modern.to_dto(),
        default_button.props().button.layout
    );
    assert_eq!("auto", default_button.props().button.layout.width_mode);
    assert_eq!(0, default_button.props().button.layout.width_value);
    assert_eq!(
        UiButtonLayoutPreset::Classic.to_dto(),
        classic_button.props().button.layout
    );
    assert_eq!(
        CUSTOM_PADDING_X,
        partial_override.props().button.layout.padding_x
    );
    assert_eq!(
        CUSTOM_PADDING_Y,
        partial_override.props().button.layout.padding_y
    );
    assert_eq!(CUSTOM_WIDTH, full_override.props().button.layout.min_width);
    assert_eq!(CUSTOM_RADIUS, full_override.props().button.layout.radius);
}

#[test]
fn button_layout_spec_constructors_resolve_custom_default_and_from_contracts() {
    let custom = custom_layout();
    assert_eq!(
        UiButtonLayoutPreset::Classic.to_dto(),
        UiButtonLayoutSpec::preset(UiButtonLayoutPreset::Classic).resolve()
    );
    assert_eq!(custom, UiButtonLayoutSpec::custom(custom.clone()).resolve());
    assert_eq!(
        UiButtonLayoutPreset::Modern.to_dto(),
        UiButtonLayoutSpec::default().resolve()
    );
    assert_eq!(custom, UiButtonLayoutSpec::from(custom.clone()).resolve());
}

#[test]
fn button_layout_label_align_center_is_part_of_core_dto_contract() {
    let default_button = UiNode::from(Button::new("Save"));
    let left_patch = UiNode::from(Button::new("Save").layout_patch(
        UiButtonLayoutPreset::Modern,
        UiButtonLayoutPatchDto::default().with_label_align("left"),
    ));
    let right_custom =
        UiNode::from(Button::new("Save").layout(custom_layout().with_label_align("right")));

    assert_eq!("center", default_button.props().button.layout.label_align);
    assert_eq!("left", left_patch.props().button.layout.label_align);
    assert_eq!("right", right_custom.props().button.layout.label_align);
}

#[test]
fn button_layout_width_mode_is_part_of_the_core_dto_contract() {
    let px = UiNode::from(Button::new("Save").layout(custom_layout().with_width_px(CUSTOM_WIDTH)));
    let percent = UiNode::from(
        Button::new("Save").layout(custom_layout().with_width_percent(CUSTOM_PERCENT_WIDTH)),
    );
    let fill = UiNode::from(Button::new("Save").layout(custom_layout().with_width_fill()));
    let patch = UiNode::from(Button::new("Save").layout_patch(
        UiButtonLayoutPreset::Modern,
        UiButtonLayoutPatchDto::default().with_width_px(CUSTOM_WIDTH),
    ));

    assert_eq!("px", px.props().button.layout.width_mode);
    assert_eq!(CUSTOM_WIDTH, px.props().button.layout.width_value);
    assert_eq!("percent", percent.props().button.layout.width_mode);
    assert_eq!(
        CUSTOM_PERCENT_WIDTH,
        percent.props().button.layout.width_value
    );
    assert_eq!("fill", fill.props().button.layout.width_mode);
    assert_eq!(0, fill.props().button.layout.width_value);
    assert_eq!("px", patch.props().button.layout.width_mode);
    assert_eq!(CUSTOM_WIDTH, patch.props().button.layout.width_value);
}

pub(super) fn custom_layout() -> UiButtonLayoutDto {
    UiButtonLayoutDto::new(
        CUSTOM_WIDTH,
        CUSTOM_HEIGHT,
        CUSTOM_PADDING_X,
        CUSTOM_PADDING_Y,
        CUSTOM_BORDER_WIDTH,
        CUSTOM_RADIUS,
        CUSTOM_ICON_GAP,
    )
}
