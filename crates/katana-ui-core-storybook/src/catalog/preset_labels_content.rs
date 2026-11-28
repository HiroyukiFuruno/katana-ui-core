pub(super) fn for_page(page: &str) -> Option<&'static [&'static str]> {
    match page {
        "card" => Some(&[
            "slots",
            "card click",
            "nested controls",
            "theme border",
            "label",
            "header",
            "footer",
            "padding",
        ]),
        "list" => Some(&["rows", "selection", "empty", "theme list", "Virtualization"]),
        "menu" => Some(&["menu items", "shortcut", "disabled", "theme menu"]),
        _ => None,
    }
}
