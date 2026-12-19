use super::*;

#[test]
fn text_area_text_entry_slots_accept_external_svg_and_callbacks() {
    let node = UiNode::from(
        TextArea::new("Notes")
            .value("line 1\nline 2")
            .leading_svg_icon_slot("Search icon", SEARCH_ICON_SVG)
            .trailing_svg_icon_button("Clear", CLEAR_ICON_SVG, "notes.clear")
            .trailing_svg_icon_button("Format", CLEAR_ICON_SVG, "notes.format")
            .clear_action("Clear notes"),
    );
    let text_entry = &node.props().text_entry;

    assert_eq!(
        Some(SEARCH_ICON_SVG),
        text_entry
            .leading_slot
            .as_ref()
            .and_then(|slot| slot.icon.as_ref())
            .map(|icon| icon.svg_source.as_str())
    );
    assert_eq!(2, text_entry.trailing_icon_buttons.len());
    assert_eq!(
        Some("notes.clear"),
        text_entry
            .trailing_icon_buttons
            .first()
            .and_then(|slot| slot.action.as_ref())
            .map(|action| action.callback.as_str())
    );
    assert_eq!(
        Some("notes.format"),
        text_entry
            .trailing_icon_buttons
            .get(1)
            .and_then(|slot| slot.action.as_ref())
            .map(|action| action.callback.as_str())
    );
    assert_eq!(
        Some("Clear notes"),
        text_entry
            .clear_action
            .as_ref()
            .map(|action| action.label.as_str())
    );
}

#[test]
fn selection_and_status_props_are_typed() {
    let checkbox = UiNode::from(Checkbox::new("Enabled").checked(true));
    let radio = UiNode::from(Radio::new("Mode").selected(true));
    let toggle = UiNode::from(Toggle::new("Live").checked(true));
    let badge = UiNode::from(
        Badge::new("Ready")
            .severity(UiTone::Success)
            .variant(UiVariant::Outline),
    );
    let color = UiNode::from(ColorSwatch::new("Accent").value("#4080ff"));

    assert!(checkbox.props().checked);
    assert!(checkbox.props().interaction.has_selection);
    assert_eq!(UiCursor::Pointer, checkbox.props().common.cursor);
    assert!(checkbox.props().common.hover_border.visible);
    assert!(radio.props().checked);
    assert_eq!(UiCursor::Pointer, radio.props().common.cursor);
    assert!(radio.props().common.hover_border.visible);
    assert!(toggle.props().checked);
    assert_eq!(UiCursor::Pointer, toggle.props().common.cursor);
    assert!(toggle.props().common.hover_border.visible);
    assert_eq!(UiCursor::Pointer, color.props().common.cursor);
    assert!(color.props().common.hover_border.visible);
    assert_eq!(UiTone::Success, badge.props().severity);
    assert_eq!(UiTone::Success, badge.props().status.severity);
    assert_eq!(UiVariant::Outline, badge.props().status.variant);
    assert_eq!(UiDismissAction::None, badge.props().status.dismiss_action);
    assert_eq!("#4080ff", color.props().interaction.value);
}

#[test]
fn progress_and_loading_props_are_typed() {
    let progress = UiNode::from(
        ProgressBar::new("Sync")
            .progress(true, 42)
            .loading_label("Sync progress"),
    );
    let loading_dots =
        UiNode::from(LoadingDots::new("Loading").animation_state(UiAnimationState::Paused));
    let spinner = UiNode::from(
        Spinner::new("Loading")
            .visual_role(UiVisualRole::Loading)
            .loading(true)
            .loading_label("Loading workspace"),
    );

    assert!(progress.props().determinate);
    assert_eq!(42, progress.props().progress_percent);
    assert_eq!(
        UiProgressMode::Determinate,
        progress.props().loading_indicator.mode
    );
    assert_eq!("Sync progress", progress.props().loading_indicator.label);
    assert_eq!(UiVisualRole::Loading, loading_dots.props().visual_role);
    assert_eq!(
        UiAnimationState::Paused,
        loading_dots.props().loading_indicator.animation_state
    );
    assert_eq!(UiVisualRole::Loading, spinner.props().visual_role);
    assert_eq!("Loading workspace", spinner.props().loading_indicator.label);
    assert!(spinner.props().loading);
}

#[test]
fn svg_icon_atoms_keep_typed_svg_props() {
    let icon = UiNode::from(
        Icon::new("Folder")
            .svg_source("<svg data-icon=\"folder\"/>")
            .icon_view_box("0 0 16 16")
            .icon_path_summary("folder outline")
            .icon_paint_policy(UiSvgPaintPolicy::StrokeOnly)
            .icon_role("directory")
            .icon_color_token("accent")
            .icon_theme_token("accent")
            .accessibility_label("Directory"),
    );
    let button = UiNode::from(
        SvgButton::new("Expand")
            .svg_icon(
                UiIconProps::new("<svg data-icon=\"chevron\"/>")
                    .view_box("0 0 12 12")
                    .path_summary("chevron right")
                    .paint_policy(UiSvgPaintPolicy::CurrentColor)
                    .role("toggle")
                    .color_token("text")
                    .theme_token("text"),
            )
            .accessibility_label("Expand directory"),
    );

    assert_eq!("<svg data-icon=\"folder\"/>", icon.props().icon.svg_source);
    assert_eq!("0 0 16 16", icon.props().icon.view_box);
    assert_eq!("folder outline", icon.props().icon.path_summary);
    assert_eq!(UiSvgPaintPolicy::StrokeOnly, icon.props().icon.paint_policy);
    assert_eq!("directory", icon.props().icon.role);
    assert_eq!("accent", icon.props().icon.color_token);
    assert_eq!("accent", icon.props().icon.theme_token);
    assert_eq!("Directory", icon.props().accessibility_label);
    assert_eq!(
        "<svg data-icon=\"chevron\"/>",
        button.props().icon.svg_source
    );
    assert_eq!("0 0 12 12", button.props().icon.view_box);
    assert_eq!("chevron right", button.props().icon.path_summary);
    assert_eq!("toggle", button.props().icon.role);
    assert_eq!("text", button.props().icon.theme_token);
    assert_eq!("Expand directory", button.props().accessibility_label);
}
