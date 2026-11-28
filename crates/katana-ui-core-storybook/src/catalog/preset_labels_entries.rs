pub(super) fn for_page(page: &str) -> Option<&'static [&'static str]> {
    text_entry_labels(page)
        .or_else(|| search_labels(page))
        .or_else(|| utility_labels(page))
}

fn text_entry_labels(page: &str) -> Option<&'static [&'static str]> {
    match page {
        "text-input" => Some(&[
            "value",
            "ime event",
            "readonly",
            "placeholder",
            "icon slot",
            "search icon",
            "icon buttons",
            "invalid",
            "theme slot",
            "disabled",
            "font role",
            "trailing slot",
            "clear action",
            "submit enter",
            "emoji",
        ]),
        "text-area" => Some(&[
            "chat composer",
            "newline key",
            "wrap policy",
            "resize handle",
            "auto grow",
            "vertical scroll",
            "horizontal scroll",
            "tab behavior",
            "vertical scrollbar",
            "horizontal scrollbar",
            "leading svg",
            "icon callbacks",
            "clear action",
            "value",
            "placeholder",
            "font role",
            "disabled",
            "readonly",
            "invalid",
            "min rows",
            "max rows",
            "ime",
            "leading slot",
            "trailing slot",
        ]),
        _ => None,
    }
}

fn search_labels(page: &str) -> Option<&'static [&'static str]> {
    match page {
        "search-box" => Some(&["search icon", "submit action", "regex case", "theme clear"]),
        "search-control-strip" => Some(&[
            "query",
            "match case",
            "whole word",
            "regex",
            "replace mode",
            "result count",
            "active index",
        ]),
        _ => None,
    }
}

fn utility_labels(page: &str) -> Option<&'static [&'static str]> {
    match page {
        "form-field" => Some(&["label", "invalid", "helper", "required", "theme field"]),
        "tooltip" => Some(&["anchor", "hover open", "placement edge", "theme overlay"]),
        "badge" => Some(&[
            "tone grid",
            "passive status",
            "small size",
            "theme badge",
            "leading icon",
            "filled variant",
        ]),
        "key-cap" => Some(&["single key", "combo", "non-macos", "theme key"]),
        "skeleton" => Some(&[
            "shape variant",
            "text lines",
            "last line ratio",
            "line thickness",
            "size fill",
            "animation wave",
            "tone accent",
            "radius round",
            "reduced motion",
            "a11y label",
            "aspect ratio",
        ]),
        _ => None,
    }
}
