use super::{
    DISABLED_PRESET_INDEX, FONT_ROLE_PRESET_INDEX, IME_PRESET_INDEX, INVALID_PRESET_INDEX,
    LEADING_SLOT_RESERVED_PRESET_INDEX, MAX_ROWS_PRESET_INDEX, MIN_ROWS_PRESET_INDEX,
    NEWLINE_PRESET_INDEX, PLACEHOLDER_PRESET_INDEX, READONLY_PRESET_INDEX, ScenarioContext,
    TEXT_AREA_LINE_COUNT, TRAILING_SLOT_RESERVED_PRESET_INDEX, VALUE_PRESET_INDEX,
    WRAP_PRESET_INDEX, chrome, slots,
};

pub(in super::super) fn line_count(
    preset_index: usize,
    screen_state: &crate::visual::screen_state::StorybookScreenState,
    instance: &'static str,
) -> usize {
    if screen_state.text_area_uses_live_value_for(instance) {
        return screen_state
            .text_area_value_for(instance)
            .lines()
            .count()
            .max(1);
    }
    static_rows(preset_index).len()
}

pub(in super::super) fn content_lines(scenario: ScenarioContext<'_>) -> Vec<String> {
    if scenario
        .screen_state
        .text_area_uses_live_value_for(scenario.selected_instance_id)
    {
        return scenario
            .screen_state
            .text_area_value_for(scenario.selected_instance_id)
            .lines()
            .map(str::to_string)
            .collect();
    }
    static_rows(scenario.preset_index)
        .iter()
        .map(|line| (*line).to_string())
        .collect()
}

pub(in super::super) fn visible_lines(
    lines: Vec<String>,
    offset: usize,
) -> [String; TEXT_AREA_LINE_COUNT] {
    let mut rows = [String::new(), String::new(), String::new(), String::new()];
    for (index, line) in lines
        .into_iter()
        .skip(offset)
        .take(TEXT_AREA_LINE_COUNT)
        .enumerate()
    {
        rows[index] = line;
    }
    rows
}

pub(super) fn static_rows(preset_index: usize) -> &'static [&'static str] {
    chrome_rows(preset_index)
        .or_else(|| slot_rows(preset_index))
        .or_else(|| text_option_rows(preset_index))
        .unwrap_or(&["chat composer", "English", "日本語 🔷", "Cmd+Enter"])
}

pub(super) fn chrome_rows(preset_index: usize) -> Option<&'static [&'static str]> {
    Some(match preset_index {
        chrome::RESIZE_PRESET_INDEX => &[
            "resize option",
            "default false",
            "handle visible",
            "corner grip",
        ],
        chrome::AUTO_GROW_PRESET_INDEX => {
            &["auto grow", "rows 2 -> 4", "resize event", "scroll=false"]
        }
        chrome::VERTICAL_SCROLL_PRESET_INDEX => &[
            "line 01", "line 02", "line 03", "line 04", "line 05", "line 06", "line 07", "line 08",
        ],
        chrome::HORIZONTAL_SCROLL_PRESET_INDEX => &[
            "long unwrapped line keeps horizontal scroll",
            "wrap=false",
            "scroll-x enabled",
            "bar hidden",
        ],
        chrome::TAB_BEHAVIOR_PRESET_INDEX => &[
            "tab behavior",
            "MoveFocus",
            "InsertTab option",
            "focus event",
        ],
        chrome::VERTICAL_SCROLLBAR_PRESET_INDEX => &[
            "line 01", "line 02", "line 03", "line 04", "line 05", "line 06", "line 07", "line 08",
        ],
        chrome::HORIZONTAL_SCROLLBAR_PRESET_INDEX => &[
            "long unwrapped line with visible horizontal scrollbar",
            "scroll-x enabled",
            "display=true",
            "wrap=false",
        ],
        _ => return None,
    })
}

pub(super) fn slot_rows(preset_index: usize) -> Option<&'static [&'static str]> {
    Some(match preset_index {
        slots::TEXT_AREA_LEADING_SVG_PRESET_INDEX => &[
            "leading svg slot",
            "caller svg source",
            "reserved left area",
            "text offset",
        ],
        slots::TEXT_AREA_TRAILING_BUTTONS_PRESET_INDEX => &[
            "trailing icon callbacks",
            "clear callback",
            "format callback",
            "caller svg buttons",
        ],
        slots::TEXT_AREA_CLEAR_ACTION_PRESET_INDEX => &[
            "clear action",
            "UiClearActionSpec",
            "callback ready",
            "textarea entry props",
        ],
        _ => return None,
    })
}

pub(super) fn text_option_rows(preset_index: usize) -> Option<&'static [&'static str]> {
    Some(match preset_index {
        NEWLINE_PRESET_INDEX => &["newline key", "Shift+Enter", "Enter submit", "multi-line"],
        WRAP_PRESET_INDEX => &["長文 line 1", "line 2 wraps", "line 3 keeps", "line 4"],
        VALUE_PRESET_INDEX => &["value option", "typed text", "state sync", "action value"],
        PLACEHOLDER_PRESET_INDEX => &[
            "placeholder",
            "empty value",
            "hint visible",
            "input contract",
        ],
        FONT_ROLE_PRESET_INDEX => &["font role", "monospace", "body text", "token change"],
        DISABLED_PRESET_INDEX => &["disabled", "read only paint", "event blocked", "muted"],
        READONLY_PRESET_INDEX => &["readonly", "focus allowed", "mutation blocked", "caret off"],
        INVALID_PRESET_INDEX => &["invalid", "danger border", "error text", "validation"],
        MIN_ROWS_PRESET_INDEX => &["min rows", "2 -> 3", "height lower bound", "layout"],
        MAX_ROWS_PRESET_INDEX => &["max rows", "6 -> 8", "height upper bound", "layout"],
        IME_PRESET_INDEX => &["ime", "composition off", "jp input", "event"],
        LEADING_SLOT_RESERVED_PRESET_INDEX => {
            &["leading slot", "reserve space", "no icon", "text offset"]
        }
        TRAILING_SLOT_RESERVED_PRESET_INDEX => {
            &["trailing slot", "reserve space", "no button", "clip width"]
        }
        _ => return None,
    })
}
