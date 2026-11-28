pub(super) fn for_page(page: &str) -> Option<&'static [&'static str]> {
    editor_labels(page)
        .or_else(|| shortcut_labels(page))
        .or_else(|| panel_labels(page))
        .or_else(|| component_labels(page))
        .or_else(|| tree_labels(page))
        .or_else(|| layout_labels(page))
}

fn editor_labels(page: &str) -> Option<&'static [&'static str]> {
    match page {
        "dynamic-array-editor" => Some(&["rows", "add remove", "reorder", "theme row"]),
        "selection-list" => Some(&["items", "select", "multi", "theme list", "Virtualization"]),
        "side-menu" => Some(&["nav tree", "select", "collapse", "theme side"]),
        "status-bar" => Some(&[
            "editor status bar",
            "chat usage bar",
            "linter summary",
            "progress segment",
            "popover segment",
            "single message",
            "severity tone",
            "dismiss action",
            "segment a11y",
        ]),
        _ => None,
    }
}

fn shortcut_labels(page: &str) -> Option<&'static [&'static str]> {
    match page {
        "shortcut-combo" => Some(&[
            "macOS",
            "Windows",
            "Linux",
            "custom separator",
            "a11y label",
        ]),
        "shortcut-cheatsheet" => Some(&[
            "cheatsheet sample",
            "カテゴリ filter",
            "two column",
            "one column",
            "select combo",
            "label",
            "groups",
            "group title",
            "items",
            "item combo",
        ]),
        "settings-list" => Some(&[
            "app settings",
            "chat settings",
            "lint settings",
            "dirty 表示",
            "query filter",
            "reset",
            "label",
            "section label",
            "section description",
            "section icon",
            "field count",
            "section footer",
            "section collapse",
            "default collapsed",
            "field label",
            "field description",
            "control options",
            "custom control",
            "set value",
        ]),
        _ => None,
    }
}

fn panel_labels(page: &str) -> Option<&'static [&'static str]> {
    match page {
        "collapsible-panel" => Some(&[
            "Explorer panel",
            "Chat history panel",
            "TOC panel",
            "Floating overlay",
            "IconOnly",
        ]),
        "virtualization" => Some(&[
            "viewport offset",
            "overscan",
            "variable rows",
            "focused sentinel",
            "measured correction",
        ]),
        "skeleton-cluster" => Some(&[
            "list loading",
            "message loading",
            "card loading",
            "paragraph loading",
            "code block loading",
            "image card loading",
        ]),
        "motion" => Some(&[
            "4 primitive",
            "reduced-motion respect",
            "force ignore",
            "per-molecule motion",
        ]),
        _ => None,
    }
}

fn component_labels(page: &str) -> Option<&'static [&'static str]> {
    match page {
        "window-control-button-group" => Some(&[
            "macOS",
            "Windows",
            "Linux",
            "fullscreen hover",
            "close only",
        ]),
        "startup-state-panel" => Some(&[
            "app boot",
            "session init",
            "update install",
            "error retry",
            "cancel action",
        ]),
        "tree-view" => Some(&[
            "folders",
            "toggle",
            "context",
            "theme tree",
            "Virtualization",
        ]),
        "drag-and-drop" => Some(&[
            "reorder list",
            "file drop",
            "tab reorder",
            "attachment drop",
            "keyboard drag",
        ]),
        _ => None,
    }
}

fn tree_labels(page: &str) -> Option<&'static [&'static str]> {
    match page {
        "closeable-tab-strip" => Some(&[
            "tab row default",
            "overflow",
            "pinned",
            "groups",
            "dirty",
            "dragging",
        ]),
        "row" => Some(&["row layout", "align", "overflow", "theme gap"]),
        "column" => Some(&["column", "align", "overflow", "theme gap"]),
        "stack" => Some(&["stacked", "z order", "overlay", "theme stack"]),
        _ => None,
    }
}

fn layout_labels(page: &str) -> Option<&'static [&'static str]> {
    match page {
        "grid" => Some(&["grid cells", "span", "overflow", "theme grid"]),
        "scroll-area" => Some(&["viewport", "scroll", "scrollbar", "theme scroll"]),
        "align-center" => Some(&["center box", "baseline", "mixed text", "theme align"]),
        _ => None,
    }
}
