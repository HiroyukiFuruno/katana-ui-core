use super::{
    Canvas, DEFAULT_TREE_SELECTED_ID, FileTree, FileTreeItem, FileTreeState,
    NESTED_TREE_SELECTED_ID, PROJECTED_SCROLL_WINDOW_ID, Rect, TextRenderer, TreeLineOptions,
    TreeRowLayout, TreeViewRenderState, UiNode, UiTreeNodeProps, UiTreeProps, VISIBLE_TREE_ROWS,
    VisualPalette, common, draw_tree_row, m, parts,
};

pub(in super::super) fn tree_view(
    canvas: &mut Canvas,
    text: &TextRenderer,
    node: &UiNode,
    palette: &VisualPalette,
    state: TreeViewRenderState<'_>,
    x: usize,
    y: usize,
) {
    common::frame(canvas, text, palette, x, y, "TreeView");
    let tree = tree_props_for_state(
        node.props().tree.clone(),
        state.scroll_offset_y,
        state.selected_id,
    );
    draw_tree_panel(
        canvas,
        text,
        tree.clone(),
        palette,
        state.scroll_offset_y,
        state.focused_id,
        state.keyboard_committed,
        x,
        y,
    );
    if tree.empty_area_context_menu {
        parts::draw_context_menu(canvas, text, palette, x, y);
    }
    parts::draw_option_strip(canvas, text, palette, &tree, x, y);
}

pub(super) fn tree_props_for_state(
    story_tree: UiTreeProps,
    scroll_offset_y: u32,
    selected_id: &str,
) -> UiTreeProps {
    let first_visible_row =
        usize::try_from(scroll_offset_y).unwrap_or(usize::MAX) / parts::ROW_HEIGHT;
    if selected_id == DEFAULT_TREE_SELECTED_ID && first_visible_row < story_tree.nodes.len() {
        return story_tree;
    }
    let rendered = FileTree::render_with_state_and_offset(
        &tree_items(),
        selected_id,
        parts::TREE_PANEL_WIDTH as u32,
        parts::TREE_PANEL_HEIGHT as u32,
        scroll_offset_y,
        &FileTreeState::default(),
    );
    let mut tree = rendered.root().children()[0].props().tree.clone();
    tree.line_display = story_tree.line_display;
    tree.line_style = story_tree.line_style;
    tree.line_width = story_tree.line_width;
    tree.icons_visible = story_tree.icons_visible;
    tree.empty_area_context_menu = story_tree.empty_area_context_menu;
    tree.toggle_trigger_area = story_tree.toggle_trigger_area;
    tree.default_open = story_tree.default_open;
    tree.active_id = PROJECTED_SCROLL_WINDOW_ID.to_string();
    tree
}

pub(super) fn draw_tree_panel(
    canvas: &mut Canvas,
    text: &TextRenderer,
    tree: UiTreeProps,
    palette: &VisualPalette,
    scroll_offset_y: u32,
    focused_id: &str,
    keyboard_committed: bool,
    x: usize,
    y: usize,
) {
    let panel = Rect::new(
        x + parts::TREE_PANEL_X,
        y + parts::TREE_PANEL_Y,
        parts::TREE_PANEL_WIDTH,
        parts::TREE_PANEL_HEIGHT,
    );
    common::fill(canvas, panel, palette.surface);
    common::outline(canvas, palette, panel);
    let line_options = TreeLineOptions {
        rows: &tree.nodes,
        style: tree.line_style,
        width: usize::from(tree.line_width.max(1)),
        visible: tree.line_display,
        icons_visible: tree.icons_visible,
    };
    let first_visible_row = if tree.active_id == PROJECTED_SCROLL_WINDOW_ID {
        0
    } else {
        usize::try_from(scroll_offset_y).unwrap_or(usize::MAX) / parts::ROW_HEIGHT
    };
    for (index, node) in tree
        .nodes
        .iter()
        .skip(first_visible_row)
        .take(VISIBLE_TREE_ROWS)
        .enumerate()
    {
        draw_tree_row(
            canvas,
            text,
            palette,
            node,
            TreeRowLayout {
                index: first_visible_row + index,
                visual_index: index,
                x,
                y,
            },
            line_options,
            focused_id,
            keyboard_committed,
        );
    }
}

pub(super) fn draw_row_selection(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    node: &UiTreeNodeProps,
    layout: TreeRowLayout,
    row_y: usize,
    keyboard_committed: bool,
) {
    if node.selected {
        common::fill(
            canvas,
            Rect::new(
                layout.x + parts::TREE_PANEL_X + m::PX_2,
                row_y - m::PX_2,
                parts::TREE_PANEL_WIDTH - m::PX_2 - m::PX_2,
                parts::ROW_HEIGHT,
            ),
            if keyboard_committed {
                common::SUCCESS
            } else {
                palette.accent
            },
        );
    }
}

pub(super) fn tree_items() -> Vec<FileTreeItem> {
    vec![
        FileTreeItem::new(DEFAULT_TREE_SELECTED_ID, DEFAULT_TREE_SELECTED_ID),
        FileTreeItem::new(NESTED_TREE_SELECTED_ID, NESTED_TREE_SELECTED_ID).icon("markdown"),
    ]
}
