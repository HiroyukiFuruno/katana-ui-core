use super::*;

pub(super) fn pixel_at(canvas: &Canvas, x: usize, y: usize) -> Option<u32> {
    canvas.pixels().get(y * canvas.width() + x).copied()
}

pub(super) fn row_center_y(row_index: usize) -> usize {
    parts::TREE_PANEL_Y + m::PX_6 + m::PX_8 + row_index * parts::ROW_HEIGHT
}

#[test]
fn tree_view_hides_guides_when_line_display_is_false() {
    let nodes = [
        (0, "root", true),
        (1, "child", true),
        (2, "grandchild", false),
    ];
    let (canvas, theme_palette) = render_tree(false, &nodes);
    let child_center_x = parts::DISCLOSURE_X + m::PX_4 + m::PX_1;

    assert_eq!(
        None,
        pixel_at(&canvas, child_center_x, row_center_y(1))
            .filter(|&color| color == theme_palette.border)
    );
    assert_eq!(
        None,
        pixel_at(
            &canvas,
            child_center_x + parts::INDENT_STEP,
            row_center_y(2)
        )
        .filter(|&color| color == theme_palette.border)
    );
}

#[test]
fn tree_view_stops_connector_extension_when_next_node_depth_drops() {
    let nodes = [(0, "root", true), (1, "child", false), (0, "after", false)];
    let (canvas, palette) = render_tree(true, &nodes);
    let parent_column_x = parts::DISCLOSURE_X + m::PX_4 + m::PX_1;
    let child_row_center_y = row_center_y(1);
    let below_child_center_y = child_row_center_y + m::PX_2;

    assert_eq!(
        Some(palette.border),
        pixel_at(&canvas, parent_column_x, child_row_center_y)
    );
    assert_eq!(
        None,
        pixel_at(&canvas, parent_column_x, below_child_center_y)
            .filter(|&color| color == palette.border)
    );
}

#[test]
fn tree_view_draws_solid_horizontal_connector_without_vertical_bleed() {
    let nodes = [(0, "root", true), (1, "child", false)];
    let (canvas, palette) = render_tree_with_style(true, TreeLineStyle::Solid, 1, true, &nodes);
    let row_center_y = row_center_y(0);
    let node_depth_center_x = parts::DISCLOSURE_X + m::PX_4 + m::PX_1;
    let connector_start_x = node_depth_center_x - (parts::INDENT_STEP - m::PX_4);
    let connector_end_x = connector_start_x + (parts::INDENT_STEP - m::PX_4);

    for x in connector_start_x..connector_end_x {
        assert_eq!(
            Some(palette.border),
            pixel_at(&canvas, x, row_center_y),
            "horizontal connector should draw border at ({x}, {row_center_y})"
        );
        assert_eq!(
            None,
            pixel_at(&canvas, x, row_center_y + 1).filter(|&color| color == palette.border)
        );
    }
}

#[test]
fn tree_view_draws_focus_outline_for_the_focused_row() {
    let facade = UiCoreFacade::new(ThemeSnapshot::dark());
    let palette = VisualPalette::from_theme(facade.theme());
    let text = TextRenderer::load(&facade, facade.default_font_role());
    let node = sample_tree(true, TreeLineStyle::Solid, 1, true, &[(0, "root", true)]);
    let mut unfocused = Canvas::new(220, 130, palette.background);
    let mut focused = Canvas::new(220, 130, palette.background);
    let base_state = TreeViewRenderState {
        scroll_offset_y: 0,
        selected_id: DEFAULT_TREE_SELECTED_ID,
        focused_id: "",
        keyboard_committed: false,
    };
    tree_view(&mut unfocused, &text, &node, &palette, base_state, 0, 0);
    tree_view(
        &mut focused,
        &text,
        &node,
        &palette,
        TreeViewRenderState {
            scroll_offset_y: 0,
            selected_id: DEFAULT_TREE_SELECTED_ID,
            focused_id: "id-0",
            keyboard_committed: false,
        },
        0,
        0,
    );

    assert_ne!(unfocused.pixels(), focused.pixels());
}

#[test]
fn tree_view_skips_horizontal_elbow_for_leaf_rows() {
    let nodes = [(0, "root", true), (1, "child", false)];
    let (canvas, palette) = render_tree_with_style(true, TreeLineStyle::Solid, 1, true, &nodes);
    let child_row_center_y = row_center_y(1);
    let child_connector_x = horizontal_connector_sample_x(1);

    assert_ne!(
        Some(palette.border),
        pixel_at(&canvas, child_connector_x, child_row_center_y)
    );
}

#[test]
fn tree_view_hides_icons_when_icons_visible_is_false() {
    let nodes = [(0, "", true)];
    let (with_icons, _) = render_tree_with_style(true, TreeLineStyle::Solid, 1, true, &nodes);
    let (without_icons, palette) =
        render_tree_with_style(true, TreeLineStyle::Solid, 1, false, &nodes);
    let icon_sample_x = parts::NODE_ICON_X + 2;
    let icon_sample_y = parts::TREE_PANEL_Y + m::PX_6 + m::PX_4;

    assert_ne!(
        Some(palette.panel),
        pixel_at(&with_icons, icon_sample_x, icon_sample_y)
    );
    assert_eq!(
        Some(palette.panel),
        pixel_at(&without_icons, icon_sample_x, icon_sample_y)
    );
}

pub(super) fn line_pixel_count(
    canvas: &Canvas,
    x: usize,
    from_y: usize,
    to_y: usize,
    color: u32,
) -> usize {
    (from_y..to_y)
        .filter(|&y| pixel_at(canvas, x, y) == Some(color))
        .count()
}

pub(super) fn horizontal_connector_sample_x(depth: usize) -> usize {
    let depth_center_x = parts::DISCLOSURE_X + m::PX_4 + m::PX_1 + depth * parts::INDENT_STEP;
    depth_center_x - (parts::INDENT_STEP - m::PX_4) + 1
}
