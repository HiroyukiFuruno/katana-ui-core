pub(super) fn for_page(page: &str) -> Option<&'static [&'static str]> {
    foundation_labels(page)
        .or_else(|| passive_labels(page))
        .or_else(|| animation_labels(page))
}

fn foundation_labels(page: &str) -> Option<&'static [&'static str]> {
    match page {
        "panel" => Some(&[
            "active panel",
            "vertical scroll",
            "horizontal scroll",
            "scrollbar toggle",
            "nested panels",
        ]),
        "theme-tokens" => Some(&[
            "dark palette",
            "light palette",
            "contrast surface",
            "accent override",
        ]),
        "text" => Some(&[
            "role grid",
            "content state",
            "mixed script",
            "theme color",
            "color token",
            "line metrics",
            "vertical center",
            "rich spans",
            "wrap mode",
        ]),
        "icon" => Some(&[
            "content value",
            "visual role",
            "a11y label",
            "theme color",
            "custom SVG",
            "svg props",
            "view box",
            "path summary",
            "paint policy",
            "icon role",
            "color token",
            "theme token",
        ]),
        _ => None,
    }
}

fn passive_labels(page: &str) -> Option<&'static [&'static str]> {
    match page {
        "chip" => Some(&[
            "filter label",
            "leading filter icon",
            "trailing dismiss icon",
            "filled chip variant",
            "danger chip tone",
            "large chip size",
            "interactive chip",
            "selected chip",
            "disabled chip",
            "dismissible chip",
            "accessible chip label",
            "chip focus ring",
        ]),
        "checkbox" => Some(&["unchecked", "checked", "disabled", "focus ring"]),
        "radio" => Some(&["unselected", "selected", "group", "focus ring"]),
        "divider" => Some(&["horizontal", "vertical", "inset", "theme line"]),
        _ => None,
    }
}

fn animation_labels(page: &str) -> Option<&'static [&'static str]> {
    match page {
        "spacer" => Some(&["fixed gap", "flex gap", "dense", "theme gap"]),
        "loading-dots" => Some(&[
            "running dots",
            "phase tick",
            "reduced motion",
            "theme label",
            "speed",
            "dot count",
            "tone",
            "size",
        ]),
        "spinner" => Some(&[
            "running spinner",
            "phase tick",
            "paused",
            "theme label",
            "speed",
            "segment count",
            "tone",
            "size",
        ]),
        "progress-bar" => Some(&[
            "determinate",
            "change",
            "empty",
            "theme track",
            "speed",
            "segment count",
            "reduced motion",
            "tone",
            "size",
        ]),
        _ => None,
    }
}
