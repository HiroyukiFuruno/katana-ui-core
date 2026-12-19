use katana_ui_core::component::ComponentAction;

use katana_ui_core::interaction::UiAction;

use katana_ui_core::molecule::{
    Accordion, AccordionGroup, AccordionGroupItem, Breadcrumb, ChoiceItem, ComboBox,
    DisclosureTriggerArea, MenuButton, ModalOverlay, Popover, SelectBox, SelectionList, SideMenu,
    SlideControl, Tabs, Tooltip,
};

use katana_ui_core::render_model::UiTree;

const SELECTED_INDEX: usize = 1;

const ITEM_COUNT: usize = 2;

const OFFSET_X: i16 = 8;

const OFFSET_Y: i16 = 12;

const TOOLTIP_OFFSET_Y: i16 = 6;

const RANGE_MINIMUM: i32 = 0;

const RANGE_MAXIMUM: i32 = 100;

const RANGE_STEP: i32 = 5;

#[test]
fn disclosure_molecules_update_open_value_and_dismiss_state() {
    let mut popover = Popover::new("Actions").open(true);
    let dismiss = UiAction::dismiss(popover.state_id().clone());
    let result = popover.apply_action(&dismiss);

    assert!(result.handled);
    assert!(!result.after.open);

    let popover_model = Popover::new("Actions")
        .placement("bottom-start")
        .offset(OFFSET_X, OFFSET_Y)
        .outside_click_dismiss(true)
        .escape_dismiss(true)
        .anchor_summary("toolbar action");
    let tooltip_model = Tooltip::new("Hint")
        .placement("top")
        .offset(0, TOOLTIP_OFFSET_Y)
        .anchor_summary("status icon");
    let overlay_model = ModalOverlay::new("Overlay")
        .backdrop("dim")
        .escape_dismiss(true)
        .focus_return("settings-button")
        .dismiss_policy("outside-disabled");
    let accordion_model = Accordion::new("Section")
        .controlled(true)
        .disabled(true)
        .multiple(true)
        .indicator_position("start")
        .trigger_area(DisclosureTriggerArea::IconAndText)
        .toggle_icon("<svg data-icon=\"chevron\"/>")
        .tree_mode(true);
    let slide_model = SlideControl::new("Opacity")
        .value("0.75")
        .range(RANGE_MINIMUM, RANGE_MAXIMUM, RANGE_STEP)
        .binding("opacity");

    assert_eq!("bottom-start", popover_model.placement_model());
    assert_eq!((OFFSET_X, OFFSET_Y), popover_model.offset_model());
    assert!(popover_model.dismisses_on_outside_click());
    assert!(popover_model.dismisses_on_escape());
    assert_eq!("toolbar action", popover_model.anchor_model());
    assert_eq!("top", tooltip_model.placement_model());
    assert_eq!("status icon", tooltip_model.anchor_model());
    assert_eq!("dim", overlay_model.backdrop_model());
    assert_eq!("settings-button", overlay_model.focus_return_model());
    assert_eq!("outside-disabled", overlay_model.dismiss_policy_model());
    assert!(accordion_model.is_controlled());
    assert!(UiTree::new(accordion_model.clone()).root().props().disabled);
    assert!(accordion_model.allows_multiple());
    assert_eq!("start", accordion_model.indicator_position_model());
    assert_eq!(
        DisclosureTriggerArea::IconAndText,
        accordion_model.trigger_area_model()
    );
    assert_eq!(
        "<svg data-icon=\"chevron\"/>",
        accordion_model.toggle_icon_model()
    );
    assert!(accordion_model.is_tree_mode());
    assert_eq!(
        (RANGE_MINIMUM, RANGE_MAXIMUM, RANGE_STEP),
        slide_model.range_model()
    );
    assert_eq!("opacity", slide_model.binding_model());
    assert!(
        UiTree::new(Tooltip::new("Hint").open(true))
            .root()
            .props()
            .interaction
            .open
    );
    assert!(
        UiTree::new(ModalOverlay::new("Overlay").open(true))
            .root()
            .props()
            .interaction
            .open
    );
    assert_eq!(
        "0.75",
        UiTree::new(SlideControl::new("Opacity").value("0.75"))
            .root()
            .props()
            .interaction
            .value
    );
}

#[test]
fn accordion_blocks_disabled_toggle_and_supports_multiple_group_open_items() {
    let mut disabled = Accordion::new("Disabled").open(false).disabled(true);
    let disabled_target = disabled.state_id().clone();
    let disabled_result = disabled.apply_action(&UiAction::accordion_toggle(disabled_target));

    assert!(!disabled_result.handled);
    assert!(!disabled_result.after.open);

    let mut group = AccordionGroup::new("Group")
        .multiple(true)
        .item(AccordionGroupItem::new("item-a", "Item A").open(true))
        .item(AccordionGroupItem::new("item-b", "Item B"));
    let group_target = group.state_id().clone();
    let group_result = group.apply_action(&UiAction::set_selected_index(group_target, 1));
    let tree = UiTree::new(group);

    assert!(group_result.handled);
    assert_eq!("opened=item-b closed=", group_result.after.value);
    assert_eq!("item-a,item-b", tree.root().props().interaction.value);
    assert!(tree.root().props().disclosure.multiple);
}

#[path = "choice_disclosure_contract/actions_selection_typed.rs"]
mod actions_selection_typed;
