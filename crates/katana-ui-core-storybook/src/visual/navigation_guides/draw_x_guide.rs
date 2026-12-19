use super::{
    CONNECTOR_LABEL_GAP, Canvas, DISCLOSURE_LINE_INSET, DISCLOSURE_SIZE, GROUP_LINE_X,
    GROUP_TEXT_X, NAV_ROW_HEIGHT, NAV_ROW_STEP, NavigationDepth, NavigationGuideContext,
    NavigationRow, PAGE_LINE_X, PAGE_TEXT_X, SECTION_LINE_X, SECTION_TEXT_X, TREE_LINE_WIDTH,
    VerticalGuideSpec, VisualPalette, level_continues_down, level_continues_up, navigation_depth,
};

pub(in super::super) fn draw_row_guides(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    context: NavigationGuideContext<'_>,
) {
    let row_depth = context.row_depth;
    let current_depth = navigation_depth(row_depth);
    let previous_depth = context
        .row_index
        .checked_sub(1)
        .and_then(|index| context.rows.get(index).map(depth_from_row));
    let next_depth = context.rows.get(context.row_index + 1).map(depth_from_row);
    let row_center_y = context.row_y + NAV_ROW_HEIGHT / 2;
    draw_vertical_guides(
        canvas,
        palette,
        current_depth,
        previous_depth,
        next_depth,
        context.row_y,
    );
    draw_horizontal_guide(
        canvas,
        palette,
        row_depth,
        context.show_text_connector,
        context.draw_horizontal_connector,
        current_depth,
        row_center_y,
    );
}

pub(in super::super) fn disclosure_x(depth: NavigationDepth) -> usize {
    match depth {
        NavigationDepth::Group => GROUP_LINE_X.saturating_sub(DISCLOSURE_LINE_INSET),
        NavigationDepth::Section => SECTION_LINE_X.saturating_sub(DISCLOSURE_LINE_INSET),
        NavigationDepth::Page => PAGE_LINE_X.saturating_sub(DISCLOSURE_LINE_INSET),
    }
}

pub(super) fn draw_vertical_guides(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    current_depth: usize,
    previous_depth: Option<usize>,
    next_depth: Option<usize>,
    row_y: usize,
) {
    let row_center_y = row_y + NAV_ROW_HEIGHT / 2;
    for level in 0..=current_depth {
        let has_up = level_continues_up(level, current_depth, previous_depth);
        let has_down = level_continues_down(level, current_depth, next_depth);
        let start_y = if has_up { row_y } else { row_center_y };
        let end_y = if has_down {
            row_y + NAV_ROW_STEP
        } else {
            row_center_y + 1
        };
        draw_vertical_guide(
            canvas,
            palette,
            VerticalGuideSpec {
                level,
                current_depth,
                start_y,
                end_y,
                row_center_y,
                connected: has_up || has_down,
            },
        );
    }
}

pub(super) fn draw_vertical_guide(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    spec: VerticalGuideSpec,
) {
    if spec.connected {
        canvas.fill_rect(
            guide_x(spec.level),
            spec.start_y,
            TREE_LINE_WIDTH,
            spec.end_y.saturating_sub(spec.start_y),
            palette.border,
        );
    } else if spec.level == spec.current_depth {
        canvas.fill_rect(
            guide_x(spec.level),
            spec.row_center_y,
            TREE_LINE_WIDTH,
            TREE_LINE_WIDTH,
            palette.border,
        );
    }
}

pub(super) fn draw_horizontal_guide(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    row_depth: NavigationDepth,
    show_text_connector: bool,
    draw_horizontal_connector: bool,
    current_depth: usize,
    row_center_y: usize,
) {
    if !draw_horizontal_connector {
        return;
    }
    let current_guide_x = guide_x(current_depth);
    let connector_target_x = guide_target_x(row_depth, show_text_connector);
    let connector_width = connector_target_x.saturating_sub(current_guide_x);
    if connector_width > 0 {
        canvas.fill_rect(
            current_guide_x,
            row_center_y,
            connector_width,
            TREE_LINE_WIDTH,
            palette.border,
        );
    }
}

pub(super) fn guide_x(level: usize) -> usize {
    match level {
        0 => GROUP_LINE_X,
        1 => SECTION_LINE_X,
        _ => PAGE_LINE_X,
    }
}

pub(super) fn guide_target_x(depth: NavigationDepth, show_text_connector: bool) -> usize {
    if show_text_connector {
        return text_x(depth).saturating_sub(CONNECTOR_LABEL_GAP);
    }
    disclosure_x(depth) + DISCLOSURE_SIZE
}

pub(super) fn depth_from_row(row: &NavigationRow) -> usize {
    match row {
        NavigationRow::Group { .. } => 0,
        NavigationRow::Section { .. } => 1,
        NavigationRow::Page { .. } => 2,
        NavigationRow::PageWithoutSection { .. } => 1,
    }
}

pub(super) fn text_x(depth: NavigationDepth) -> usize {
    match depth {
        NavigationDepth::Group => GROUP_TEXT_X,
        NavigationDepth::Section => SECTION_TEXT_X,
        NavigationDepth::Page => PAGE_TEXT_X,
    }
}
