use super::{
    CommandKeyboardInput, CommandLauncherAction, CommandResultRow, KeyCombo, KeyKind, KeyModifiers,
    NamedKey, ReplaceMode, SEARCH_ACTIVE_INDEX, SEARCH_RESULT_COUNT, ShortcutCombo, StoryCatalog,
    StoryExample, UiCallbackLog, atom, molecule, molecule_virtualization, search_navigation_logs,
    search_query_and_option_logs,
};

pub(in super::super) fn examples() -> Vec<StoryExample> {
    vec![command_palette_story(), search_control_strip_story()]
}

pub(super) fn command_palette_story() -> StoryExample {
    let virtualization = command_palette_virtualization();
    let mut palette = command_palette(&virtualization);
    let logs = command_palette_logs(&mut palette, &virtualization);
    StoryCatalog::interactive_story("command-palette", palette, logs)
}

pub(super) fn command_palette_virtualization() -> molecule::VirtualizationConfig {
    molecule_virtualization::estimated_config(molecule_virtualization::COMMAND_TOTAL_COUNT, Some(0))
}

pub(super) fn command_palette(
    virtualization: &molecule::VirtualizationConfig,
) -> molecule::CommandPalette {
    molecule::CommandPalette::new("Command palette")
        .open(true)
        .query("open")
        .result_row(command_row("open-file", "Open File", "workspace"))
        .result_row(command_row("format", "Format Document", "editor"))
        .result_row(CommandResultRow::new("locked", "Locked command").disabled("readonly"))
        .result_row(command_row("theme", "Switch Theme", "app"))
        .result_row(command_row("recent", "Open Recent", "workspace"))
        .highlighted_index(Some(0))
        .virtualization(virtualization.clone())
        .child(molecule::SearchBox::new("Command query").value("open"))
        .child(katana_ui_core::atom::Badge::new(
            molecule_virtualization::compact_label(virtualization),
        ))
}

pub(super) fn command_palette_logs(
    palette: &mut molecule::CommandPalette,
    virtualization: &molecule::VirtualizationConfig,
) -> Vec<UiCallbackLog> {
    let target = palette.state_id().clone();
    let query = palette.apply_launcher_action(CommandLauncherAction::SetQuery("theme".into()));
    let highlight =
        palette.apply_launcher_action(CommandLauncherAction::Keyboard(CommandKeyboardInput::Home));
    let execute =
        palette.apply_launcher_action(CommandLauncherAction::Keyboard(CommandKeyboardInput::Enter));
    let closed = palette.apply_launcher_action(CommandLauncherAction::Close);
    let logs = vec![
        UiCallbackLog::new(
            target.clone(),
            "command_query_changed",
            "query=open highlighted=0",
            format!("events={query:?}"),
        ),
        UiCallbackLog::new(
            target.clone(),
            "command_highlight_moved",
            "highlighted=theme",
            format!("events={highlight:?}"),
        ),
        UiCallbackLog::new(
            target.clone(),
            "command_execute",
            "highlighted=theme",
            format!("events={execute:?}"),
        ),
        UiCallbackLog::new(
            target.clone(),
            "command_close",
            "open=true",
            format!("events={closed:?}"),
        ),
        molecule_virtualization::log(
            palette.state_id().clone(),
            "command_palette_virtualization_range",
            virtualization,
        ),
    ];
    logs
}

pub(super) fn command_row(
    id: &'static str,
    label: &'static str,
    provider: &'static str,
) -> CommandResultRow {
    CommandResultRow::new(id, label)
        .secondary_label(provider)
        .provider_id(provider)
        .group_id("commands")
        .icon("command")
        .shortcut(ShortcutCombo::new(
            label,
            KeyCombo::new(
                KeyModifiers::command_shift(),
                KeyKind::Named(NamedKey::Enter),
            ),
        ))
}

pub(super) fn search_control_strip_story() -> StoryExample {
    let mut strip = search_control_strip();
    let logs = search_control_strip_logs(&mut strip);
    StoryCatalog::interactive_story("search-control-strip", strip, logs)
}

pub(super) fn search_control_strip() -> molecule::SearchControlStrip {
    molecule::SearchControlStrip::new("Search control strip")
        .query("head")
        .result_position(SEARCH_RESULT_COUNT, Some(SEARCH_ACTIVE_INDEX))
        .replace_mode(ReplaceMode::Visible)
        .replace_value("title")
        .child(atom::Text::new(
            "settings: query match_case whole_word regex replace_mode result_count active_index",
        ))
        .child(atom::Text::new(
            "state: query=heading match_case=true whole_word=true regex=true replace=title result=3 / 12",
        ))
        .child(atom::Text::new(
            "event: SearchQueryChanged SearchOptionChanged SearchNavigationRequested ReplaceRequested",
        ))
        .child(atom::Text::new(
            "action: query option navigate replace result-position",
        ))
        .child(atom::Text::new(
            "preset: workspace search editor find editor replace viewer search history search",
        ))
        .child(atom::Text::new("quality: typed options state_id result_count event_contract"))
}

pub(super) fn search_control_strip_logs(
    strip: &mut molecule::SearchControlStrip,
) -> Vec<UiCallbackLog> {
    let mut logs = search_query_and_option_logs(strip);
    logs.extend(search_navigation_logs(strip));
    logs
}
