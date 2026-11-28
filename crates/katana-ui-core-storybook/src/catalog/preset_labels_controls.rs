pub(super) fn for_page(page: &str) -> Option<&'static [&'static str]> {
    button_labels(page).or_else(|| selection_labels(page))
}

fn button_labels(page: &str) -> Option<&'static [&'static str]> {
    match page {
        "button" | "text-button" | "svg-button" | "icon-text-button" => Some(&[
            "modern",
            "classic",
            "basic",
            "dense",
            "visible",
            "disabled",
            "focusable",
            "width",
            "height",
            "border",
            "label",
            "tab index",
            "z index",
            "command",
            "keyboard",
            "icon position",
            "layout preset",
            "svg source",
            "aria label",
        ]),
        "toggle" => Some(&["off", "on action", "disabled", "theme switch"]),
        "slide-control" => Some(&["track", "drag", "step", "theme knob"]),
        "segmented-toggle" => Some(&[
            "segments",
            "select action",
            "disabled segment",
            "theme marker",
        ]),
        _ => None,
    }
}

fn selection_labels(page: &str) -> Option<&'static [&'static str]> {
    match page {
        "select-box" => Some(&["items", "open", "selected index", "placeholder", "disabled"]),
        "combo-box" => Some(&[
            "items",
            "open",
            "selected index",
            "value",
            "placeholder",
            "disabled",
            "readonly",
            "input value",
            "filter result",
            "free input",
            "keyboard nav",
            "placement",
            "highlight",
            "long list",
            "outside dismiss",
            "framed",
            "trigger summary",
            "select callback",
            "invalid",
        ]),
        "menu-button" => Some(&["trigger", "open menu", "disabled", "theme menu"]),
        "color-swatch" => Some(&["palette", "select color", "disabled", "theme ring"]),
        _ => None,
    }
}
