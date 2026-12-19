use super::{
    Canvas, GROUP_TEXT_X, NAV_GROUP_TEXT_SIZE, NAV_ROW_HEIGHT, NAV_ROW_WIDTH, NAV_ROW_X,
    NAV_TEXT_SIZE, NavigationBranchContext, NavigationDepth, NavigationGuideContext,
    NavigationGuideOptions, NavigationPageContext, NavigationRenderOptions, SECTION_TEXT_X,
    SELECTED_ACCENT_WIDTH, StoryGroup, StorySection, TextRenderer, TextVerticalBox, VisualPalette,
    disclosure_x, draw_disclosure, draw_navigation_panel, draw_page_guides, draw_row_guides,
    draw_visible_rows, page_text_x,
};

pub(in super::super) fn draw(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    options: NavigationRenderOptions<'_>,
) {
    let guides = NavigationGuideOptions {
        show_lines: options.show_lines,
        show_text_connectors: options.show_text_connectors,
    };
    draw_navigation_panel(canvas, palette);
    draw_visible_rows(canvas, text, palette, options, guides);
}

pub(super) fn draw_group(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    group: StoryGroup,
    context: NavigationBranchContext<'_>,
) {
    canvas.fill_rect(
        NAV_ROW_X,
        context.row.y,
        NAV_ROW_WIDTH,
        NAV_ROW_HEIGHT,
        palette.code_background,
    );
    draw_disclosure(
        canvas,
        palette,
        disclosure_x(NavigationDepth::Group),
        context.open,
        context.row.y,
    );
    if context.guides.show_lines {
        draw_row_guides(
            canvas,
            palette,
            NavigationGuideContext {
                row_depth: NavigationDepth::Group,
                show_text_connector: context.guides.show_text_connectors,
                draw_horizontal_connector: true,
                rows: context.row.rows,
                row_index: context.row.row_index,
                row_y: context.row.y,
            },
        );
    }
    text.draw_centered(
        canvas,
        group.label(),
        GROUP_TEXT_X,
        TextVerticalBox::new(context.row.y, NAV_ROW_HEIGHT as f32),
        NAV_GROUP_TEXT_SIZE,
        palette.muted,
    );
}

pub(super) fn draw_section(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    section: StorySection,
    context: NavigationBranchContext<'_>,
) {
    canvas.fill_rect(
        NAV_ROW_X,
        context.row.y,
        NAV_ROW_WIDTH,
        NAV_ROW_HEIGHT,
        palette.code_background,
    );
    draw_disclosure(
        canvas,
        palette,
        disclosure_x(NavigationDepth::Section),
        context.open,
        context.row.y,
    );
    if context.guides.show_lines {
        draw_row_guides(
            canvas,
            palette,
            NavigationGuideContext {
                row_depth: NavigationDepth::Section,
                show_text_connector: context.guides.show_text_connectors,
                draw_horizontal_connector: true,
                rows: context.row.rows,
                row_index: context.row.row_index,
                row_y: context.row.y,
            },
        );
    }
    text.draw_centered(
        canvas,
        section.label(),
        SECTION_TEXT_X,
        TextVerticalBox::new(context.row.y, NAV_ROW_HEIGHT as f32),
        NAV_GROUP_TEXT_SIZE,
        palette.muted,
    );
}

pub(super) fn draw_page(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    page: &str,
    context: NavigationPageContext<'_>,
) {
    let text_color = if context.selected {
        palette.text
    } else {
        palette.muted
    };
    draw_page_background(canvas, palette, context);
    draw_page_guides(canvas, palette, context);
    text.draw_centered(
        canvas,
        page,
        page_text_x(context.depth),
        TextVerticalBox::new(context.row.y, NAV_ROW_HEIGHT as f32),
        NAV_TEXT_SIZE,
        text_color,
    );
}

pub(super) fn draw_page_background(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    context: NavigationPageContext<'_>,
) {
    let fill = if context.selected {
        palette.selection
    } else {
        palette.surface
    };
    canvas.fill_rect(
        NAV_ROW_X,
        context.row.y,
        NAV_ROW_WIDTH,
        NAV_ROW_HEIGHT,
        fill,
    );
    if context.selected {
        canvas.fill_rect(
            NAV_ROW_X,
            context.row.y,
            SELECTED_ACCENT_WIDTH,
            NAV_ROW_HEIGHT,
            palette.accent,
        );
    }
}
