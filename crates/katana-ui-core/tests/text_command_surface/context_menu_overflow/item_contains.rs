use super::*;

pub(super) fn overflow_presentation() -> ContextMenuPresentation {
    ContextMenuPresentation {
        visible: true,
        items: vec![
            ContextMenuPresentationItem::action("context.save", "保存 ⭐️"),
            ContextMenuPresentationItem::action("context.format", "整形"),
            ContextMenuPresentationItem {
                kind: ContextMenuItemKind::Submenu,
                ..ContextMenuPresentationItem::action(ROOT_ID, ROOT_LABEL)
                    .child(direct_item(0))
                    .child(direct_item(1))
                    .child(direct_item(2))
                    .child(direct_item(3))
                    .child(direct_item(4))
                    .child(direct_item(5))
                    .child(direct_item(6))
                    .child(direct_item(7))
                    .child(direct_item(8))
                    .child(direct_item(9))
                    .child(code_submenu())
                    .child(direct_item(10))
                    .child(direct_item(11))
                    .child(direct_item(12))
                    .child(direct_item(13))
                    .child(disabled_item())
            },
            ContextMenuPresentationItem {
                kind: ContextMenuItemKind::Submenu,
                ..ContextMenuPresentationItem::action("context.ingest", "画像 👩‍💻")
                    .child(ContextMenuPresentationItem::action(
                        "image.file",
                        "ファイル",
                    ))
                    .child(ContextMenuPresentationItem::action(
                        "image.clipboard-image",
                        "クリップボード画像",
                    ))
            },
        ],
    }
}

pub(super) fn direct_item(index: usize) -> ContextMenuPresentationItem {
    ContextMenuPresentationItem::action(
        format!("direct.{index:02}"),
        format!("直接項目 {index:02} ⭐️"),
    )
}

pub(super) fn code_submenu() -> ContextMenuPresentationItem {
    let mut item = ContextMenuPresentationItem {
        kind: ContextMenuItemKind::Submenu,
        ..ContextMenuPresentationItem::action(CODE_ID, "入れ子 code 👩‍💻")
    };
    for (index, id) in [
        "text",
        "markdown",
        "bash",
        "zsh",
        "mermaid",
        "drawio",
        "plantuml",
        "json",
        "yaml",
        "toml",
        "rust",
        "typescript",
        "javascript",
        "python",
        "html",
        "css",
        "sql",
    ]
    .iter()
    .enumerate()
    {
        item = item.child(ContextMenuPresentationItem::action(
            format!("code.{id}"),
            format!("コード種別 {index:02} ⭐️"),
        ));
    }
    item
}

pub(super) fn disabled_item() -> ContextMenuPresentationItem {
    ContextMenuPresentationItem {
        enabled: false,
        ..ContextMenuPresentationItem::action(DISABLED_ID, "無効項目 ⭐️")
    }
}

pub(super) fn assert_accesskit_omits(
    full: &egui::FullOutput,
    hidden_label: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let update = full
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or_else(|| error("AccessKit update was absent"))?;
    let hidden = update.nodes.iter().any(|(_, node)| {
        node.role() == egui::accesskit::Role::MenuItem
            && node
                .label()
                .is_some_and(|label| label.contains(hidden_label))
    });
    require(
        !hidden,
        "AccessKit exposed a menu item outside the public frame record",
    )
}

pub(super) fn item_bounds(
    output: &EguiTextCommandSurfaceOutput,
    id: &str,
) -> Result<UiRect, Box<dyn std::error::Error>> {
    menu_record(output)?
        .items
        .iter()
        .find(|item| item.id == id)
        .map(|item| item.bounds)
        .ok_or_else(|| error("requested item was absent from the public frame record"))
}

pub(super) fn outside_point(
    output: &EguiTextCommandSurfaceOutput,
) -> Result<egui::Pos2, Box<dyn std::error::Error>> {
    let root = output.root_bounds;
    let menu = menu_record(output)?.bounds;
    [
        egui::pos2(root.x as f32 + 1.0, root.y as f32 + 1.0),
        egui::pos2(
            root.x.saturating_add_unsigned(root.width).saturating_sub(1) as f32,
            root.y as f32 + 1.0,
        ),
    ]
    .into_iter()
    .find(|point| !contains(menu, *point))
    .ok_or_else(|| error("KUC root did not expose an outside point"))
}

pub(super) fn contains(bounds: UiRect, point: egui::Pos2) -> bool {
    point.x >= bounds.x as f32
        && point.x < bounds.x.saturating_add_unsigned(bounds.width) as f32
        && point.y >= bounds.y as f32
        && point.y < bounds.y.saturating_add_unsigned(bounds.height) as f32
}

pub(super) fn contains_rect(bounds: UiRect, item: UiRect) -> bool {
    item.x >= bounds.x
        && item.y >= bounds.y
        && item.x.saturating_add_unsigned(item.width)
            <= bounds.x.saturating_add_unsigned(bounds.width)
        && item.y.saturating_add_unsigned(item.height)
            <= bounds.y.saturating_add_unsigned(bounds.height)
}
