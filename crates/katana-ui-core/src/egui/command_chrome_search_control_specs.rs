use crate::molecule::command_chrome::{
    CommandChromeSearchAction, CommandChromeSearchStrip, CommandChromeText, SearchControlIconSlot,
    SearchControlIcons, SearchControlStrings,
};
use crate::molecule::structured::{
    ReplaceMode, SearchControlStripAction, SearchNavigationDirection, SearchOptionKind,
    SearchOptions, SearchReplaceScope,
};
use crate::render_model::UiIconProps;

#[derive(Clone)]
pub(super) struct ControlSpec {
    pub(super) id: &'static str,
    pub(super) text: CommandChromeText,
    pub(super) icon: Option<UiIconProps>,
    pub(super) enabled: bool,
    pub(super) active: bool,
    pub(super) action: Option<CommandChromeSearchAction>,
}

pub(super) fn specs(strip: &CommandChromeSearchStrip) -> Vec<ControlSpec> {
    let strings = strip.strings_model();
    let icons = strip.icons_model();
    let options = *strip.options_model();
    let navigation = strip.capabilities_model().navigation.is_available()
        && strip.result_count_model().unwrap_or_default() > 0;
    let replace = strip.replace_mode_model() == ReplaceMode::Visible
        && strip.capabilities_model().replace.is_available();
    let mut values = option_specs(strings, icons, options, strip);
    values.extend(navigation_specs(strings, icons, navigation));
    values.push(ControlSpec::summary(
        "result-summary",
        strip.result_summary_model(),
    ));
    if strip.replace_mode_model() != ReplaceMode::Hidden {
        values.extend(replace_specs(strings, icons, replace));
    }
    values.push(close_spec(strings, icons, strip));
    values
}

fn option_specs(
    strings: &SearchControlStrings,
    icons: &SearchControlIcons,
    options: SearchOptions,
    strip: &CommandChromeSearchStrip,
) -> Vec<ControlSpec> {
    vec![
        ControlSpec::action(
            "match-case",
            strings.match_case.clone(),
            icons.icon_for(SearchControlIconSlot::MatchCase).cloned(),
            true,
            options.match_case,
            SearchControlStripAction::ToggleSearchOption(SearchOptionKind::MatchCase),
        ),
        ControlSpec::action(
            "whole-word",
            strings.whole_word.clone(),
            icons.icon_for(SearchControlIconSlot::WholeWord).cloned(),
            true,
            options.whole_word,
            SearchControlStripAction::ToggleSearchOption(SearchOptionKind::WholeWord),
        ),
        ControlSpec::action(
            "use-regex",
            strings.use_regex.clone(),
            icons.icon_for(SearchControlIconSlot::UseRegex).cloned(),
            strip.capabilities_model().regex.is_available(),
            options.use_regex,
            SearchControlStripAction::ToggleSearchOption(SearchOptionKind::UseRegex),
        ),
    ]
}

fn navigation_specs(
    strings: &SearchControlStrings,
    icons: &SearchControlIcons,
    enabled: bool,
) -> [ControlSpec; 2] {
    [
        ControlSpec::action(
            "previous",
            strings.previous.clone(),
            icons.icon_for(SearchControlIconSlot::Previous).cloned(),
            enabled,
            false,
            SearchControlStripAction::Navigate(SearchNavigationDirection::Previous),
        ),
        ControlSpec::action(
            "next",
            strings.next.clone(),
            icons.icon_for(SearchControlIconSlot::Next).cloned(),
            enabled,
            false,
            SearchControlStripAction::Navigate(SearchNavigationDirection::Next),
        ),
    ]
}

fn replace_specs(
    strings: &SearchControlStrings,
    icons: &SearchControlIcons,
    enabled: bool,
) -> [ControlSpec; 2] {
    [
        ControlSpec::action(
            "replace-one",
            strings.replace_one.clone(),
            icons.icon_for(SearchControlIconSlot::ReplaceOne).cloned(),
            enabled,
            false,
            SearchControlStripAction::Replace(SearchReplaceScope::One),
        ),
        ControlSpec::action(
            "replace-all",
            strings.replace_all.clone(),
            icons.icon_for(SearchControlIconSlot::ReplaceAll).cloned(),
            enabled,
            false,
            SearchControlStripAction::Replace(SearchReplaceScope::All),
        ),
    ]
}

fn close_spec(
    strings: &SearchControlStrings,
    icons: &SearchControlIcons,
    strip: &CommandChromeSearchStrip,
) -> ControlSpec {
    ControlSpec {
        id: "close",
        text: strings.close.clone(),
        icon: icons.icon_for(SearchControlIconSlot::Close).cloned(),
        enabled: strip.capabilities_model().close.is_available(),
        active: false,
        action: Some(CommandChromeSearchAction::RequestClose),
    }
}

impl ControlSpec {
    fn action(
        id: &'static str,
        text: CommandChromeText,
        icon: Option<UiIconProps>,
        enabled: bool,
        active: bool,
        action: SearchControlStripAction,
    ) -> Self {
        Self {
            id,
            text,
            icon,
            enabled,
            active,
            action: Some(CommandChromeSearchAction::Strip { action }),
        }
    }

    fn summary(id: &'static str, text: String) -> Self {
        Self {
            id,
            text: CommandChromeText::new(text.clone(), String::new(), text),
            icon: None,
            enabled: false,
            active: false,
            action: None,
        }
    }
}
