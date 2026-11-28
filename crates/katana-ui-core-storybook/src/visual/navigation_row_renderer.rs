use super::{
    Canvas, NavigationBranchContext, NavigationGuideOptions, NavigationPageContext,
    NavigationRenderOptions, NavigationRow, NavigationRowContext, PageDepth, TextRenderer,
    VisualPalette, draw_group, draw_page, draw_section,
};

pub(super) fn draw_navigation_row(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    row: &NavigationRow,
    options: NavigationRenderOptions<'_>,
    guides: NavigationGuideOptions,
    row_context: NavigationRowContext<'_>,
) {
    match row {
        NavigationRow::Group(group) => draw_group(
            canvas,
            text,
            palette,
            *group,
            NavigationBranchContext {
                open: options.expansion.is_open(*group),
                row: row_context,
                guides,
            },
        ),
        NavigationRow::Section { group, section } => draw_section(
            canvas,
            text,
            palette,
            *section,
            NavigationBranchContext {
                open: options.expansion.is_section_open(*group, *section),
                row: row_context,
                guides,
            },
        ),
        NavigationRow::Page { page, .. } => draw_page(
            canvas,
            text,
            palette,
            page,
            page_context(options, guides, row_context, PageDepth::Section, page),
        ),
        NavigationRow::PageWithoutSection { page, .. } => draw_page(
            canvas,
            text,
            palette,
            page,
            page_context(options, guides, row_context, PageDepth::Sectionless, page),
        ),
    }
}

fn page_context<'a>(
    options: NavigationRenderOptions<'_>,
    guides: NavigationGuideOptions,
    row: NavigationRowContext<'a>,
    depth: PageDepth,
    page: &str,
) -> NavigationPageContext<'a> {
    NavigationPageContext {
        selected: page == options.selected_page,
        depth,
        row,
        guides,
    }
}
