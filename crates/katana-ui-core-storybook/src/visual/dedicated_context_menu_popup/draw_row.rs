use super::{
    Canvas, MenuRowSpec, Rect, ScenarioContext, TextRenderer, VisualPalette, cm, common,
    dedicated_context_menu_submenu, m,
};

pub(in super::super) fn draw_menu(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    let menu = Rect::new(
        x + cm::MENU_X,
        y + cm::MENU_Y,
        cm::MENU_WIDTH,
        cm::MENU_HEIGHT,
    );
    common::fill(canvas, menu, palette.panel);
    common::outline(canvas, palette, menu);
    draw_rows(canvas, text, palette, scenario.preset_index, x, y);
    draw_interaction_border(canvas, palette, scenario, x, y);
    if scenario.screen_state.state_label == "context_menu.submenu=[2]" {
        dedicated_context_menu_submenu::draw(canvas, text, palette, x, y);
    }
}

pub(super) fn draw_interaction_border(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    let highlighted =
        scenario.screen_state.preview_hovered || scenario.screen_state.is_button_focused();
    if !highlighted {
        return;
    }
    let rect = dedicated_context_menu_submenu::insert_row_rect(x, y);
    canvas.stroke_rect(
        rect.x,
        rect.y,
        rect.width,
        rect.height,
        palette.hover_border,
    );
}

pub(super) fn draw_rows(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    preset_index: usize,
    x: usize,
    y: usize,
) {
    draw_row(canvas, text, palette, x, y, MenuRowSpec::edit());
    draw_row(canvas, text, palette, x, y, MenuRowSpec::copy());
    draw_row(canvas, text, palette, x, y, MenuRowSpec::insert());
    draw_divider(canvas, palette, x, y, cm::ROW_DIVIDER);
    draw_row(
        canvas,
        text,
        palette,
        x,
        y,
        MenuRowSpec::preset(preset_index),
    );
}

pub(super) fn draw_row(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    x: usize,
    y: usize,
    spec: MenuRowSpec<'_>,
) {
    let row_y = y + cm::MENU_Y + cm::MENU_ROW_TOP_OFFSET + spec.index * cm::MENU_ROW_HEIGHT;
    let fill = if spec.active {
        palette.accent
    } else {
        palette.panel
    };
    let color = if spec.active {
        palette.background
    } else {
        palette.text
    };
    draw_row_fill(canvas, fill, x, row_y);
    draw_row_icon(canvas, palette, x, row_y);
    draw_row_text(canvas, text, x, row_y, spec, color);
}

pub(super) fn draw_row_fill(canvas: &mut Canvas, fill: u32, x: usize, row_y: usize) {
    canvas.fill_rect(
        x + cm::MENU_X + cm::MENU_ROW_FILL_X_OFFSET,
        row_y,
        cm::MENU_WIDTH - cm::MENU_ROW_FILL_WIDTH_INSET,
        cm::MENU_ROW_HEIGHT,
        fill,
    );
}

pub(super) fn draw_row_icon(canvas: &mut Canvas, palette: &VisualPalette, x: usize, row_y: usize) {
    canvas.stroke_rect(
        x + cm::MENU_X + cm::MENU_ROW_ICON_X_OFFSET,
        row_y + cm::MENU_ROW_ICON_Y_OFFSET,
        cm::ICON_SIZE,
        cm::ICON_SIZE,
        palette.border,
    );
}

pub(super) fn draw_row_text(
    canvas: &mut Canvas,
    text: &TextRenderer,
    x: usize,
    row_y: usize,
    spec: MenuRowSpec<'_>,
    color: u32,
) {
    text.draw(
        canvas,
        spec.label,
        x + cm::MENU_X + cm::MENU_ROW_LABEL_X_OFFSET,
        row_y + cm::MENU_ROW_ICON_Y_OFFSET,
        m::FONT_8,
        if spec.destructive {
            common::DANGER
        } else {
            color
        },
    );
    text.draw(
        canvas,
        spec.shortcut,
        x + cm::MENU_X + cm::MENU_ROW_SHORTCUT_X_OFFSET,
        row_y + cm::MENU_ROW_ICON_Y_OFFSET,
        m::FONT_7,
        color,
    );
}

pub(super) fn draw_divider(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    x: usize,
    y: usize,
    index: usize,
) {
    let line_y = y + cm::MENU_Y + cm::DIVIDER_Y_OFFSET + index * cm::MENU_ROW_HEIGHT;
    common::fill(
        canvas,
        Rect::new(
            x + cm::MENU_X + cm::DIVIDER_X_OFFSET,
            line_y,
            cm::MENU_WIDTH - cm::DIVIDER_WIDTH_INSET,
            cm::DIVIDER_HEIGHT,
        ),
        palette.border,
    );
}
