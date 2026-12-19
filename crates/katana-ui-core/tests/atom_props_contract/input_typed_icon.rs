use super::*;

#[test]
fn input_reserved_leading_and_plain_trailing_slots_keep_typed_placement() {
    let reserved = UiNode::from(Input::new("Search").leading_slot_reserved("Search icon"));
    let trailing = UiNode::from(Input::new("Search").trailing_slot("Result count"));

    assert_eq!(
        Some(UiSlotPlacement::Leading),
        reserved
            .props()
            .text_entry
            .leading_slot
            .as_ref()
            .map(|slot| slot.placement)
    );
    assert_eq!(
        Some(UiSlotPlacement::Trailing),
        trailing
            .props()
            .text_entry
            .trailing_slot
            .as_ref()
            .map(|slot| slot.placement)
    );
}

#[test]
fn text_icon_and_keycap_carry_accessibility_and_visual_roles() {
    let text = UiNode::from(Text::new("Title").visual_role(UiVisualRole::Content));
    let icon = UiNode::from(Icon::new("Search"));
    let key_cap = UiNode::from(
        KeyCap::new("Cmd K")
            .accessibility_label("Command shortcut")
            .visual_role(UiVisualRole::Shortcut),
    );

    assert_eq!(UiVisualRole::Content, text.props().visual_role);
    assert_eq!(UiVisualRole::Icon, icon.props().visual_role);
    assert_eq!("Command shortcut", key_cap.props().accessibility_label);
    assert_eq!(UiVisualRole::Shortcut, key_cap.props().visual_role);
}

#[test]
fn button_props_are_typed_and_action_ready() {
    let node = UiNode::from(
        Button::new("Save")
            .variant(UiVariant::Filled)
            .tone(UiTone::Accent)
            .size(UiSize::Large)
            .loading(true)
            .focusable(true),
    );

    assert_eq!(UiVariant::Filled, node.props().variant);
    assert_eq!(UiTone::Accent, node.props().tone);
    assert_eq!(UiSize::Large, node.props().size);
    assert_eq!("Save", node.props().label);
    assert!(node.props().loading);
    assert!(node.props().focusable);
    assert_eq!(UiCursor::Pointer, node.props().common.cursor);
}

#[test]
fn input_props_are_typed() {
    let node = UiNode::from(
        Input::new("Search")
            .placeholder("Search command")
            .readonly(true)
            .invalid(true)
            .value("query")
            .leading_svg_icon_slot("Search icon", SEARCH_ICON_SVG)
            .trailing_svg_icon_button("Clear", CLEAR_ICON_SVG, "input.clear")
            .trailing_svg_icon_button("Match word", CLEAR_ICON_SVG, "input.match_word")
            .trailing_svg_icon_button("Match case", CLEAR_ICON_SVG, "input.match_case")
            .clear_action("Clear search")
            .visual_role(UiVisualRole::Input),
    );

    assert_eq!("Search command", node.props().placeholder);
    assert!(node.props().readonly);
    assert!(node.props().invalid);
    assert_eq!("query", node.props().interaction.value);
    assert_eq!(UiVisualRole::Input, node.props().visual_role);
    assert_eq!(
        Some(UiSlotPlacement::Leading),
        node.props()
            .text_entry
            .leading_slot
            .as_ref()
            .map(|slot| slot.placement)
    );
    assert_eq!(
        Some(true),
        node.props()
            .text_entry
            .leading_slot
            .as_ref()
            .map(|slot| slot.reserve_space)
    );
    assert_eq!(
        Some(SEARCH_ICON_SVG),
        node.props()
            .text_entry
            .leading_slot
            .as_ref()
            .and_then(|slot| slot.icon.as_ref())
            .map(|icon| icon.svg_source.as_str())
    );
    assert_eq!(
        Some("Clear"),
        node.props()
            .text_entry
            .trailing_slot
            .as_ref()
            .map(|slot| slot.label.as_str())
    );
    assert_eq!(3, node.props().text_entry.trailing_icon_buttons.len());
    assert_eq!(
        Some("input.clear"),
        node.props()
            .text_entry
            .trailing_icon_buttons
            .first()
            .and_then(|slot| slot.action.as_ref())
            .map(|action| action.callback.as_str())
    );
    assert_eq!(
        Some("input.match_case"),
        node.props()
            .text_entry
            .trailing_icon_buttons
            .get(2)
            .and_then(|slot| slot.action.as_ref())
            .map(|action| action.callback.as_str())
    );
    assert_eq!(
        Some("Clear search"),
        node.props()
            .text_entry
            .clear_action
            .as_ref()
            .map(|action| action.label.as_str())
    );
}

#[test]
fn input_text_entry_defaults_do_not_reserve_icon_space() {
    let node = UiNode::from(Input::new("Plain").value("query"));

    assert!(node.props().text_entry.leading_slot.is_none());
    assert!(node.props().text_entry.trailing_slot.is_none());
    assert!(node.props().text_entry.trailing_icon_buttons.is_empty());
}
