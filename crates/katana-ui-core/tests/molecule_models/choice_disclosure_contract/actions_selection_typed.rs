use super::*;

#[test]
fn choice_molecules_keep_typed_items_and_apply_selection_actions() {
    let mut select = SelectBox::new("Theme")
        .placeholder("Select theme")
        .open(true)
        .item(ChoiceItem::new("dark", "Dark"))
        .item(ChoiceItem::new("light", "Light"));

    let result = select.apply_action(&UiAction::set_selected_index(
        select.state_id().clone(),
        SELECTED_INDEX,
    ));
    let tree = UiTree::new(select);

    assert!(result.handled);
    assert!(!tree.root().props().interaction.open);
    assert_eq!(
        SELECTED_INDEX,
        tree.root().props().interaction.selected_index
    );
    assert_eq!(ITEM_COUNT, tree.root().props().interaction.item_count);
    assert_eq!("Select theme", tree.root().props().placeholder);

    let combo = ComboBox::new("Command")
        .input_value("for")
        .invalid(true)
        .free_input(true)
        .keyboard_navigation("arrow-down selects next filtered command")
        .filter_result(ChoiceItem::new("format", "Format"))
        .item(ChoiceItem::new("format", "Format"))
        .selected_index(0);
    let menu = MenuButton::new("Menu")
        .framed(false)
        .trigger_summary("icon button trigger")
        .select_action("open")
        .item(ChoiceItem::new("open", "Open"));
    let tabs = Tabs::new("Tabs")
        .icon_action("pin-tab")
        .item(
            ChoiceItem::new("preview", "Preview")
                .pinned(true)
                .closeable(true)
                .dirty(true)
                .group("work")
                .svg_icon("<svg data-icon=\"markdown\"/>"),
        )
        .selected_index(0);
    let breadcrumb = Breadcrumb::new("Path")
        .crumb_action("navigate-root")
        .long_list(true)
        .open(true)
        .placement("bottom-start")
        .item(ChoiceItem::new("/", "Root"));
    let side = SideMenu::new("Side")
        .hover_expansion(true)
        .item(ChoiceItem::new("files", "Files"))
        .selected_index(0);
    let list = SelectionList::new("List")
        .section("Recent")
        .marker("check")
        .more_row(true)
        .item(ChoiceItem::new("one", "One"));

    assert_eq!("format", combo.items()[0].value);
    assert!(UiTree::new(combo.clone()).root().props().invalid);
    assert_eq!("for", combo.input_model());
    assert_eq!("format", combo.filter_results()[0].value);
    assert!(combo.allows_free_input());
    assert_eq!(
        Some("format"),
        combo
            .selected_option()
            .map(|selected| selected.value.as_str())
    );
    assert_eq!(
        "arrow-down selects next filtered command",
        combo.keyboard_navigation_summary()
    );
    assert_eq!("open", menu.items()[0].value);
    assert!(!menu.framed_model());
    assert_eq!("icon button trigger", menu.trigger_model());
    assert_eq!("open", menu.select_action_model());
    assert_eq!("preview", tabs.items()[0].value);
    assert!(tabs.items()[0].pinned);
    assert!(tabs.items()[0].closeable);
    assert!(tabs.items()[0].dirty);
    assert_eq!("work", tabs.items()[0].group);
    assert_eq!("<svg data-icon=\"markdown\"/>", tabs.items()[0].svg_icon);
    assert_eq!("pin-tab", tabs.icon_action_model());
    assert_eq!("/", breadcrumb.items()[0].value);
    assert_eq!("navigate-root", breadcrumb.crumb_action_model());
    assert!(breadcrumb.is_long_list());
    assert_eq!("bottom-start", breadcrumb.placement_model());
    assert!(
        UiTree::new(breadcrumb.clone())
            .root()
            .props()
            .interaction
            .open
    );
    assert_eq!("files", side.items()[0].value);
    assert!(side.hover_expansion_model());
    assert_eq!("one", list.items()[0].value);
    assert_eq!("Recent", list.section_model());
    assert_eq!("check", list.marker_model());
    assert!(list.has_more_row());
}

#[test]
fn selection_list_accepts_typed_select_actions_and_syncs_state() {
    let mut list = SelectionList::new("Selection")
        .item(ChoiceItem::new("first", "First"))
        .item(ChoiceItem::new("second", "Second"))
        .item(ChoiceItem::new("third", "Third"));
    let target = list.state_id().clone();
    let selected = list.apply_action(&UiAction::select_box_selected(target.clone(), 1));
    let moved = list.apply_action(&UiAction::set_selected_index(target, 2));
    let tree = UiTree::new(list);
    let interaction = &tree.root().props().interaction;

    assert!(selected.handled);
    assert!(
        selected
            .callback_log
            .iter()
            .any(|it| it.action == "select_box_selected")
    );
    assert!(moved.handled);
    assert!(
        moved
            .callback_log
            .iter()
            .any(|it| it.action == "set_selected_index")
    );
    assert_eq!(2, interaction.selected_index);
    assert!(interaction.has_selection);
    assert_eq!("third", interaction.value);
    assert!(!interaction.open);
}
