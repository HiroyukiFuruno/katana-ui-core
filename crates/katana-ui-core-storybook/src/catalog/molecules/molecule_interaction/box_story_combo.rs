use super::{
    ComponentAction, FIRST_OPTION_INDEX, SECOND_OPTION_INDEX, StoryCatalog, StoryExample,
    TOOLTIP_DELAY_MS, TOOLTIP_MAX_WIDTH, UiAction, UiCallbackLog, accordion_story, atom,
    hover_card_story, layout, modal_story, molecule, notification_toast_story, popover_story,
    segmented_toggle_story, select_box_harness, select_box_logs,
};

pub(in super::super) fn examples() -> Vec<StoryExample> {
    vec![
        menu_story(),
        tooltip_story(),
        modal_story::modal_story(),
        accordion_story::accordion_story(),
        combo_box_story(),
        menu_button_story(),
        modal_story::modal_overlay_story(),
        notification_toast_story(),
        popover_story::popover_story(),
        hover_card_story::hover_card_story(),
        segmented_toggle_story(),
        select_box_story(),
    ]
}

pub(super) fn menu_story() -> StoryExample {
    let menu = molecule::Menu::new("Menu")
        .child(atom::Button::new("Open"))
        .child(atom::Button::new("Close"))
        .child(atom::Button::new("Disabled").disabled(true));
    let node: katana_ui_core::render_model::UiNode = menu.clone().into();
    let target = node.props().state_id.clone();
    let logs = vec![
        UiCallbackLog::new(target.clone(), "menu_open", "open=false", "open=true"),
        UiCallbackLog::new(target.clone(), "menu_close", "open=true", "open=false"),
        UiCallbackLog::new(
            target.clone(),
            "menu_select",
            "selected=none",
            "selected=open",
        ),
        UiCallbackLog::new(
            target,
            "menu_shortcut_activate",
            "shortcut=Cmd+O",
            "selected=open",
        ),
    ];
    StoryCatalog::interactive_story("menu", menu, logs)
}

pub(super) fn tooltip_story() -> StoryExample {
    let mut tooltip = molecule::Tooltip::new("Tooltip")
        .hover_trigger(true)
        .delay_ms(TOOLTIP_DELAY_MS)
        .max_width(TOOLTIP_MAX_WIDTH)
        .child(atom::Icon::new("Info"))
        .child(atom::Text::new("Hint"));
    let target = tooltip.state_id().clone();
    let result = tooltip.apply_action(&UiAction::hover(target, true));
    StoryCatalog::interactive_story("tooltip", tooltip, result.callback_log)
}

pub(super) fn combo_box_story() -> StoryExample {
    let combo = combo_box();
    let logs = combo_box_logs(&combo);
    StoryCatalog::interactive_story("combo-box", combo_box_harness(combo), logs)
}

pub(super) fn combo_box() -> molecule::ComboBox {
    molecule::ComboBox::new("Combo box")
        .item(molecule::ChoiceItem::new("one", "One"))
        .item(molecule::ChoiceItem::new("two", "Two"))
        .child(atom::Input::new("Search"))
        .child(atom::Text::new("Option"))
}

pub(super) fn combo_box_logs(combo: &molecule::ComboBox) -> Vec<UiCallbackLog> {
    let target = combo.state_id().clone();
    let mut logs = vec![UiCallbackLog::new(
        target.clone(),
        "combo_state_read",
        "open=false query=empty selected=none",
        "open=false query=empty selected=none",
    )];
    logs.push(UiCallbackLog::new(
        target.clone(),
        "combo_filter",
        "query=empty",
        "query=tw",
    ));
    let mut log_select = combo.clone().open(true).value("tw");
    let result = log_select.apply_action(&UiAction::select_box_selected(
        target.clone(),
        SECOND_OPTION_INDEX,
    ));
    logs.extend(result.callback_log);
    logs.push(UiCallbackLog::new(
        target.clone(),
        "combo_select",
        "selected=none",
        "selected=two",
    ));
    logs.push(UiCallbackLog::new(
        target.clone(),
        "combo_reset",
        "query=tw selected=two",
        "query=empty selected=none",
    ));
    logs
}

pub(super) fn combo_box_harness(combo: molecule::ComboBox) -> layout::Column {
    let target = combo.state_id().clone();
    let typed: katana_ui_core::render_model::UiNode = combo.clone().into();
    let typed_state = typed.props().interaction.summary();
    layout::Column::new()
        .child(combo)
        .child(
            layout::Row::new()
                .child(atom::Button::new("state read"))
                .child(atom::Button::new("filter"))
                .child(atom::Button::new("select two"))
                .child(atom::Button::new("reset")),
        )
        .child(atom::Text::new(format!(
            "typed state: state_id={} {}",
            target.as_str(),
            typed_state
        )))
}

pub(super) fn menu_button_story() -> StoryExample {
    let mut menu = molecule::MenuButton::new("Menu button")
        .open(true)
        .item(molecule::ChoiceItem::new("open", "Open"))
        .child(atom::Button::new("Trigger"))
        .child(molecule::Menu::new("Menu"));
    let target = menu.state_id().clone();
    let result = menu.apply_action(&UiAction::select_box_selected(target, FIRST_OPTION_INDEX));
    StoryCatalog::interactive_story("menu-button", menu, result.callback_log)
}

pub(super) fn select_box_story() -> StoryExample {
    let select = select_box();
    let logs = select_box_logs(&select);
    StoryCatalog::interactive_story("select-box", select_box_harness(select), logs)
}

pub(super) fn select_box() -> molecule::SelectBox {
    molecule::SelectBox::new("Select box")
        .placement("bottom-start")
        .item(molecule::ChoiceItem::new("light", "Light"))
        .item(molecule::ChoiceItem::new("dark", "Dark"))
        .item(molecule::ChoiceItem::new("system", "System"))
        .child(atom::Button::new("Trigger"))
        .child(molecule::List::new("Options"))
}
