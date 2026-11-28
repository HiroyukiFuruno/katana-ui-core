pub(super) fn for_page(page: &str) -> Option<&'static [&'static str]> {
    panel_labels(page)
        .or_else(|| overlay_labels(page))
        .or_else(|| color_labels(page))
        .or_else(|| command_labels(page))
}

fn panel_labels(page: &str) -> Option<&'static [&'static str]> {
    match page {
        "accordion" => Some(&[
            "closed",
            "open",
            "disabled",
            "controlled",
            "multiple",
            "tree mode",
            "reduced motion",
            "trigger areas",
        ]),
        "split-pane" => Some(&[
            "axis vertical",
            "wide gap",
            "center alignment",
            "overflow scroll",
            "ratio percent",
            "min percent clamp",
            "max percent clamp",
            "reset percent",
            "wide handle",
            "keyboard resize mode",
        ]),
        _ => None,
    }
}

fn overlay_labels(page: &str) -> Option<&'static [&'static str]> {
    match page {
        "modal" => Some(&[
            "native window",
            "escape close",
            "focus return",
            "parent block",
            "title footer size",
        ]),
        "modal-overlay" => Some(&[
            "overlay dialog",
            "backdrop close",
            "escape close",
            "focus trap",
            "dismiss disabled",
        ]),
        "notification-toast" => Some(&["toast", "dismiss", "ToastStackManager", "theme toast"]),
        _ => None,
    }
}

fn color_labels(page: &str) -> Option<&'static [&'static str]> {
    match page {
        "popover" => Some(&[
            "anchor",
            "placement",
            "auto flip",
            "offset width",
            "outside+escape close",
            "focus handling",
            "slot content",
        ]),
        "hover-card" => Some(&[
            "delayed open",
            "pointer follow",
            "focus trigger",
            "rich content",
            "actions",
        ]),
        "color-picker-rgba" => Some(&[
            "rgba value",
            "string value",
            "open panel",
            "hue slider",
            "alpha slider",
            "blend mode",
            "color plane",
            "trigger size",
            "title text",
            "rgb mode",
            "panel scale",
            "trigger border",
            "eyedropper action",
            "readonly block",
            "disabled block",
        ]),
        _ => None,
    }
}

fn command_labels(page: &str) -> Option<&'static [&'static str]> {
    match page {
        "code-diff" => Some(&[
            "mode split",
            "whitespace visible",
            "direction vertical",
            "context collapsed",
            "item count compact",
            "scroll sync off",
            "markdown language",
        ]),
        "command-palette" => Some(&[
            "command palette",
            "search results",
            "slash launcher",
            "disabled rows",
            "virtualized results",
            "Virtualization",
        ]),
        _ => None,
    }
}
