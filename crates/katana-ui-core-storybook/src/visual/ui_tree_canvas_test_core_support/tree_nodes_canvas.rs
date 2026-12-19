use super::*;

pub(in crate::visual) fn render_canvas(root: UiNode) -> Canvas {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(
        RENDER_CANVAS_WIDTH,
        RENDER_CANVAS_HEIGHT,
        palette.background,
    );
    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: RENDER_CANVAS_WIDTH,
            height: RENDER_CANVAS_HEIGHT,
            scroll_y: 0.0,
        },
    );
    canvas
}

pub(in crate::visual) fn left_pane_like_tree_canvas_root() -> UiNode {
    UiNode::new(UiNodeKind::Row, "")
        .child(UiNode::new(UiNodeKind::TreeView, "").tree(tree_nodes()))
        .child(code_text_node())
}

pub(in crate::visual) fn tree_nodes() -> UiTreeProps {
    tree_nodes_for_test("src", true)
}

pub(in crate::visual) fn tree_nodes_for_test(label: &str, selected: bool) -> UiTreeProps {
    UiTreeProps {
        nodes: vec![
            UiTreeNodeProps::new("src", label, 0, UiTreeNodeKind::Directory).selected(selected),
        ],
        ..UiTreeProps::default()
    }
}

pub(in crate::visual) fn nested_tree_nodes(line_display: bool) -> UiTreeProps {
    UiTreeProps {
        line_display,
        icons_visible: true,
        nodes: vec![
            UiTreeNodeProps::new("assets", "assets", 0, UiTreeNodeKind::Directory),
            UiTreeNodeProps::new("assets/fixtures", "fixtures", 1, UiTreeNodeKind::Directory),
            UiTreeNodeProps::new(
                "assets/fixtures/sample.md",
                "sample.md",
                2,
                UiTreeNodeKind::File,
            ),
        ],
        ..UiTreeProps::default()
    }
}

pub(in crate::visual) fn context_menu_node_for_test() -> UiNode {
    UiNode::new(UiNodeKind::ContextMenu, "task-context-menu").context_menu(UiContextMenuProps {
        anchor: UiContextMenuAnchor::Pointer {
            x: CONTEXT_MENU_ANCHOR_X,
            y: CONTEXT_MENU_ANCHOR_Y,
        },
        min_width: CONTEXT_MENU_MIN_WIDTH,
        items: vec![
            UiContextMenuItem::new("[ ]", "未実施", UiContextMenuItemKind::Radio),
            UiContextMenuItem::new("[-]", "保留", UiContextMenuItemKind::Radio).checked(true),
            UiContextMenuItem::new("[/]", "実施中", UiContextMenuItemKind::Radio),
        ],
        ..UiContextMenuProps::default()
    })
}

pub(in crate::visual) fn settings_list_root() -> UiNode {
    SettingsList::new("App settings")
        .density(SettingsListDensity::Compact)
        .section(
            SettingsSection::new("display", "Display")
                .field(SettingsField::new(
                    "dark",
                    "Dark",
                    SettingsControl::Toggle { checked: true },
                ))
                .field(SettingsField::new(
                    "theme",
                    "Theme",
                    SettingsControl::Select {
                        options: vec![SettingsControlOption::new("dark", "Dark")],
                        selected: "dark".to_string(),
                    },
                ))
                .field(SettingsField::new(
                    "slide",
                    "Slide",
                    SettingsControl::Input {
                        value: "2/5".to_string(),
                    },
                )),
        )
        .into()
}

pub(in crate::visual) fn hovered_interaction() -> UiInteractionState {
    UiInteractionState {
        hovered: true,
        ..UiInteractionState::default()
    }
}

pub(in crate::visual) fn count_pixel(canvas: &Canvas, expected: u32) -> usize {
    canvas.pixels().iter().filter(|it| **it == expected).count()
}

pub(in crate::visual) fn first_row_for_color(canvas: &Canvas, expected: u32) -> Option<usize> {
    let width = canvas.width();
    for y in 0..canvas.height() {
        for x in 0..width {
            if pixel_at(canvas, x, y) == Some(expected) {
                return Some(y);
            }
        }
    }
    None
}

pub(in crate::visual) fn pixel_at(canvas: &Canvas, x: usize, y: usize) -> Option<u32> {
    canvas
        .pixels()
        .get(y.saturating_mul(canvas.width()) + x)
        .copied()
}

pub(in crate::visual) fn rightmost_content_x(canvas: &Canvas, background: u32) -> Option<usize> {
    canvas
        .pixels()
        .iter()
        .rposition(|pixel| *pixel != background)
        .map(|index| index % canvas.width())
}

pub(in crate::visual) fn first_row_content_x_after(
    canvas: &Canvas,
    color: u32,
    minimum_x: usize,
) -> Option<usize> {
    for y in 0..canvas.height() {
        for x in minimum_x..canvas.width() {
            if pixel_at(canvas, x, y) == Some(color) {
                return Some(x);
            }
        }
    }
    None
}
