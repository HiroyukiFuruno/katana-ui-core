use super::{
    BODY_SIZE, CODE_SIZE, Canvas, FIRST_ROW_Y_OFFSET, INSPECTOR_HEIGHT, INSPECTOR_WIDTH,
    INSPECTOR_X, INSPECTOR_Y, META_SIZE, ROW_HEIGHT, RenderContext, SECTION_ACCENT_WIDTH,
    SECTION_HEADER_HEIGHT, SECTION_TITLE_Y_OFFSET, SECTION_WIDTH, SECTION_X, SUBTITLE_Y,
    ScenarioContext, StoryExample, TEXT_X, TITLE_SIZE, TITLE_Y, TextRenderer, UiNode,
    VisualPalette, button_options, draw_scrollable_sections, inspector_rows, panel_options,
    settings_title,
};

pub(in super::super) fn draw(
    canvas: &mut Canvas,
    render: RenderContext<'_>,
    selected: Option<(&UiNode, &StoryExample)>,
    scenario: ScenarioContext<'_>,
) {
    draw_panel_chrome(canvas, render.text, render.palette);
    draw_scrollable_sections(canvas, render, selected, scenario);
}

pub(super) fn draw_panel_chrome(canvas: &mut Canvas, text: &TextRenderer, palette: &VisualPalette) {
    canvas.fill_rect(
        INSPECTOR_X,
        INSPECTOR_Y,
        INSPECTOR_WIDTH,
        INSPECTOR_HEIGHT,
        palette.surface,
    );
    canvas.stroke_rect(
        INSPECTOR_X,
        INSPECTOR_Y,
        INSPECTOR_WIDTH,
        INSPECTOR_HEIGHT,
        palette.border,
    );
    text.draw(
        canvas,
        "Inspector",
        SECTION_X,
        TITLE_Y,
        TITLE_SIZE,
        palette.text,
    );
    text.draw(
        canvas,
        "settings / state / event / action",
        SECTION_X,
        SUBTITLE_Y,
        META_SIZE,
        palette.muted,
    );
}

pub(super) fn draw_settings(
    canvas: &mut Canvas,
    render: RenderContext<'_>,
    node: &UiNode,
    example: &StoryExample,
    scenario: ScenarioContext<'_>,
    y: usize,
) -> usize {
    if button_options::is_button_page(example.page) {
        return button_options::draw_controls(canvas, render.text, render.palette, scenario, y);
    }
    if example.page == "panel" {
        return panel_options::draw_controls(canvas, render.code_text, render.palette, scenario, y);
    }
    draw_section(
        canvas,
        render.code_text,
        render.palette,
        settings_title(example),
        &inspector_rows::settings_rows(node, example, scenario),
        y,
    )
}

pub(super) fn draw_state(
    canvas: &mut Canvas,
    render: RenderContext<'_>,
    node: &UiNode,
    scenario: ScenarioContext<'_>,
    y: usize,
) -> usize {
    draw_section(
        canvas,
        render.code_text,
        render.palette,
        "State",
        &inspector_rows::state_rows(node, scenario),
        y,
    )
}

pub(super) fn draw_history(
    canvas: &mut Canvas,
    render: RenderContext<'_>,
    example: &StoryExample,
    scenario: ScenarioContext<'_>,
    y: usize,
) -> usize {
    draw_section(
        canvas,
        render.code_text,
        render.palette,
        "Event / Action",
        &inspector_rows::history_rows(example, scenario),
        y,
    )
}

pub(super) fn draw_quality(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    y: usize,
) {
    draw_section(
        canvas,
        text,
        palette,
        "Quality",
        &inspector_rows::quality_rows(scenario),
        y,
    );
}

pub(super) fn draw_section(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    title: &str,
    rows: &[String],
    y: usize,
) -> usize {
    let height = SECTION_HEADER_HEIGHT + rows.len() * ROW_HEIGHT;
    canvas.fill_rect(SECTION_X, y, SECTION_WIDTH, height, palette.code_background);
    canvas.stroke_rect(SECTION_X, y, SECTION_WIDTH, height, palette.border);
    canvas.fill_rect(SECTION_X, y, SECTION_ACCENT_WIDTH, height, palette.accent);
    text.draw(
        canvas,
        title,
        TEXT_X,
        y + SECTION_TITLE_Y_OFFSET,
        BODY_SIZE,
        palette.text,
    );
    let mut row_y = y + FIRST_ROW_Y_OFFSET;
    for row in rows {
        text.draw(canvas, row, TEXT_X, row_y, CODE_SIZE, palette.muted);
        row_y += ROW_HEIGHT;
    }
    y + height
}
