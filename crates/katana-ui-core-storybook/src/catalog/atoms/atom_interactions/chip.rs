use super::{
    ChipAction, ChipKeyboardInput, ChipTone, ChipVariant, ComponentAction, StoryCatalog,
    StoryExample, UiAction, UiCallbackLog, UiSize, UiTone, UiVisualRole, atom,
    storybook_svg_fixtures,
};

pub(in super::super) fn chip() -> StoryExample {
    let mut chip = atom::Chip::new("filter: 日本語")
        .leading_icon("filter")
        .tone(ChipTone::Accent)
        .variant(ChipVariant::Outline)
        .interactive(true)
        .selected(true)
        .dismissible(true)
        .focused(true);
    let target = chip.state_id().clone();
    let events = chip.apply_action(ChipAction::Keyboard(ChipKeyboardInput::Backspace));
    let log = UiCallbackLog::new(
        target,
        "chip_dismiss",
        "selected=true dismissed=false",
        format!("events={events:?}"),
    );
    StoryCatalog::interactive_story("chip", chip, vec![log])
}

pub(in super::super) fn input() -> StoryExample {
    let mut input = atom::Input::new("Text input")
        .focusable(true)
        .placeholder("日本語 input")
        .leading_svg_icon_slot("Search icon", storybook_svg_fixtures::SEARCH_SVG)
        .input_background_token("input.background")
        .visual_role(UiVisualRole::Input)
        .value("typed");
    let target = input.state_id().clone();
    let result = input.apply_action(&UiAction::input_value(target, "typed 日本語 🔷"));
    StoryCatalog::interactive_story("text-input", input, result.callback_log)
}

pub(in super::super) fn checkbox() -> StoryExample {
    let mut checkbox = atom::Checkbox::new("Markdown Linter")
        .accessibility_label("Checkbox")
        .visual_role(UiVisualRole::Control)
        .checked(false);
    let target = checkbox.state_id().clone();
    let mut logs = vec![UiCallbackLog::new(
        target.clone(),
        "checkbox_state_read",
        "checked=false",
        "checked=false",
    )];
    let toggle = checkbox.apply_action(&UiAction::checkbox_checked(target.clone(), true));
    logs.extend(toggle.callback_log);
    logs.push(UiCallbackLog::new(
        target.clone(),
        "checkbox_toggle",
        "checked=false",
        "checked=true",
    ));
    logs.push(UiCallbackLog::new(
        target.clone(),
        "checkbox_state_read",
        "checked=true",
        "checked=true",
    ));
    let reset = checkbox.apply_action(&UiAction::checkbox_checked(target.clone(), false));
    logs.extend(reset.callback_log);
    logs.push(UiCallbackLog::new(
        target.clone(),
        "checkbox_reset",
        "checked=true",
        "checked=false",
    ));
    logs.push(UiCallbackLog::new(
        target.clone(),
        "checkbox_state_read",
        "checked=false",
        "checked=false",
    ));
    StoryCatalog::interactive_story("checkbox", checkbox, logs)
}

pub(in super::super) fn radio() -> StoryExample {
    let mut radio = atom::Radio::new("Radio")
        .accessibility_label("Radio")
        .visual_role(UiVisualRole::Control)
        .selected(false);
    let target = radio.state_id().clone();
    let mut logs = vec![UiCallbackLog::new(
        target.clone(),
        "radio_state_read",
        "selected=false",
        "selected=false",
    )];
    let select = radio.apply_action(&UiAction::radio_selected(target.clone()));
    logs.extend(select.callback_log);
    logs.push(UiCallbackLog::new(
        target.clone(),
        "radio_select",
        "selected=false",
        "selected=true",
    ));
    logs.push(UiCallbackLog::new(
        target.clone(),
        "radio_state_read",
        "selected=true",
        "selected=true",
    ));
    let reset = atom::Radio::new("Radio")
        .accessibility_label("Radio")
        .visual_role(UiVisualRole::Control)
        .set_state(radio.state_snapshot())
        .selected(false);
    logs.push(UiCallbackLog::new(
        target.clone(),
        "radio_reset",
        "selected=true",
        "selected=false",
    ));
    logs.push(UiCallbackLog::new(
        target.clone(),
        "radio_state_read",
        "selected=false",
        "selected=false",
    ));
    StoryCatalog::interactive_story("radio", reset, logs)
}

pub(in super::super) fn badge() -> StoryExample {
    let badge = atom::Badge::new("Badge")
        .accessibility_label("Status badge")
        .visual_role(UiVisualRole::Status)
        .tone(UiTone::Success)
        .size(UiSize::Small);
    StoryCatalog::story("badge", badge)
}
