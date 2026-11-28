pub(super) fn for_page(page: &str) -> Option<&'static [&'static str]> {
    message_labels(page)
        .or_else(|| tab_labels(page))
        .or_else(|| toolbar_labels(page))
}

fn message_labels(page: &str) -> Option<&'static [&'static str]> {
    match page {
        "context-menu" => Some(&[
            "編集器右クリック",
            "explorer 空領域",
            "tab bar",
            "message 行",
            "leading icon + shortcut",
        ]),
        "banner" => Some(&[
            "保存失敗",
            "adapter 未接続",
            "添付サイズ超過",
            "成功通知",
            "details 展開",
            "title 表示",
            "leading icon",
            "sticky placement",
        ]),
        "toast-stack-manager" => Some(&[
            "位置 6 種類",
            "dedup ById",
            "pause_on_hover",
            "queue 上限超過",
            "action 付き toast",
        ]),
        _ => None,
    }
}

fn tab_labels(page: &str) -> Option<&'static [&'static str]> {
    match page {
        "tabs" => Some(&[
            "workspace tabs",
            "add close",
            "pin lock",
            "move reorder",
            "grouped tabs",
            "overflow menu",
            "active follow",
            "icon",
            "dirty",
            "closeable",
            "tone",
            "tooltip",
            "a11y label",
            "group color",
            "group collapse",
            "overflow width",
            "group auto expand",
        ]),
        _ => None,
    }
}

fn toolbar_labels(page: &str) -> Option<&'static [&'static str]> {
    match page {
        "toolbar" => Some(&[
            "overflow menu",
            "split action",
            "display mode",
            "density",
            "accelerator",
            "context anchor",
            "action priority",
            "action accelerator",
            "action split",
            "action group",
            "action tooltip",
            "action a11y",
            "action disabled",
            "group label",
            "group divider",
            "split disabled",
            "split tooltip",
            "split a11y",
        ]),
        "breadcrumb" => Some(&["trail", "click", "overflow", "theme crumb"]),
        _ => None,
    }
}
