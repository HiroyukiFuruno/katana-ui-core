use super::*;

pub(super) fn sample_tree(
    line_display: bool,
    line_style: TreeLineStyle,
    line_width: u8,
    icons_visible: bool,
    nodes: &[(usize, &str, bool)],
) -> UiNode {
    let mut tree = TreeView::new("Tree settings").line_display(line_display);
    tree = tree.line_style(line_style);
    tree = tree.line_width(line_width);
    tree = tree.icons_visible(icons_visible);
    for (index, (depth, label, directory)) in nodes.iter().enumerate() {
        let node = if *directory {
            TreeNode::new(format!("id-{index}"), *label, *depth).directory()
        } else {
            TreeNode::new(format!("id-{index}"), *label, *depth)
        };
        tree = tree.item(node);
    }
    tree.into()
}

pub(super) fn render_tree(
    line_display: bool,
    nodes: &[(usize, &str, bool)],
) -> (Canvas, VisualPalette) {
    render_tree_with_style(line_display, TreeLineStyle::Solid, 1, true, nodes)
}

pub(super) fn render_tree_with_style(
    line_display: bool,
    line_style: TreeLineStyle,
    line_width: u8,
    icons_visible: bool,
    nodes: &[(usize, &str, bool)],
) -> (Canvas, VisualPalette) {
    render_tree_with_style_and_offset(
        line_display,
        line_style,
        line_width,
        icons_visible,
        nodes,
        0,
    )
}

pub(super) fn render_tree_with_style_and_offset(
    line_display: bool,
    line_style: TreeLineStyle,
    line_width: u8,
    icons_visible: bool,
    nodes: &[(usize, &str, bool)],
    scroll_offset_y: u32,
) -> (Canvas, VisualPalette) {
    let facade = UiCoreFacade::new(ThemeSnapshot::dark());
    let theme_palette = VisualPalette::from_theme(facade.theme());
    let text = TextRenderer::load(&facade, facade.default_font_role());
    let mut canvas = Canvas::new(220, 130, theme_palette.background);
    let node = sample_tree(line_display, line_style, line_width, icons_visible, nodes);
    tree_view(
        &mut canvas,
        &text,
        &node,
        &theme_palette,
        TreeViewRenderState {
            scroll_offset_y,
            selected_id: DEFAULT_TREE_SELECTED_ID,
            focused_id: "",
            keyboard_committed: false,
        },
        0,
        0,
    );
    (canvas, theme_palette)
}

#[test]
fn tree_view_scroll_offset_changes_visible_rows() {
    let nodes = [
        (0, "root", true),
        (1, "child", true),
        (2, "grandchild", false),
        (0, "after", false),
    ];
    let (top, _) =
        render_tree_with_style_and_offset(true, TreeLineStyle::Solid, 1, true, &nodes, 0);
    let (scrolled, _) = render_tree_with_style_and_offset(
        true,
        TreeLineStyle::Solid,
        1,
        true,
        &nodes,
        parts::ROW_HEIGHT as u32,
    );

    assert!(
        top.text_runs().iter().any(|run| run.text() == "root"),
        "top viewport should show the root row"
    );
    assert!(
        !scrolled.text_runs().iter().any(|run| run.text() == "root"),
        "scrolled viewport must not keep rendering the first row"
    );
    assert!(
        scrolled.text_runs().iter().any(|run| run.text() == "after"),
        "scrolled viewport should reveal a later row"
    );
}

#[test]
fn tree_view_draws_lines_with_styled_pattern() {
    let nodes = [(0, "root", true), (1, "child", false)];
    let (solid_canvas, palette) =
        render_tree_with_style(true, TreeLineStyle::Solid, 1, true, &nodes);
    let (dotted_canvas, _) = render_tree_with_style(true, TreeLineStyle::Dotted, 1, true, &nodes);
    let (dashed_canvas, _) = render_tree_with_style(true, TreeLineStyle::Dashed, 1, true, &nodes);
    let line_x = parts::DISCLOSURE_X + m::PX_4 + m::PX_1;
    let from = row_center_y(0);
    let to = from + parts::ROW_HEIGHT + m::PX_2;
    let solid_count = line_pixel_count(&solid_canvas, line_x, from, to, palette.border);
    let dotted_count = line_pixel_count(&dotted_canvas, line_x, from, to, palette.border);
    let dashed_count = line_pixel_count(&dashed_canvas, line_x, from, to, palette.border);

    assert!(solid_count > dashed_count);
    assert!(dashed_count > dotted_count);
    assert!(dotted_count > 0);
}

#[test]
fn tree_view_applies_line_width() {
    let nodes = [(0, "root", true), (1, "child", false)];
    let (canvas, palette) = render_tree_with_style(true, TreeLineStyle::Solid, 2, true, &nodes);
    let line_x = parts::DISCLOSURE_X + m::PX_4 + m::PX_1;
    let sample_y = row_center_y(0);

    assert_eq!(Some(palette.border), pixel_at(&canvas, line_x, sample_y));
    assert_eq!(
        Some(palette.border),
        pixel_at(&canvas, line_x + 1, sample_y)
    );
}

#[test]
fn tree_view_draws_horizontal_elbow_for_directory_rows() {
    let nodes = [(0, "root", true), (1, "child", true)];
    let (canvas, palette) = render_tree_with_style(true, TreeLineStyle::Solid, 1, true, &nodes);
    let child_row_center_y = row_center_y(1);
    let child_connector_x = horizontal_connector_sample_x(1);

    assert_eq!(
        Some(palette.border),
        pixel_at(&canvas, child_connector_x, child_row_center_y)
    );
}
