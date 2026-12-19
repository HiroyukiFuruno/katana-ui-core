use super::{
    CONTROL_COUNT, CONTROL_HEIGHT, CONTROL_WIDTH, CONTROL_X_OFFSET, CONTROL_Y_OFFSET, Canvas,
    FIRST_ROW_Y_OFFSET, HEIGHT_VALUE_SUFFIX, LABEL_SIZE, LABEL_X_OFFSET, LayoutRect, ROW_GAP,
    ROW_HEIGHT, ROW_WIDTH, ROW_X, SECTION_ACCENT_WIDTH, SECTION_HEADER_HEIGHT,
    SECTION_TITLE_X_OFFSET, SECTION_TITLE_Y_OFFSET, SECTION_WIDTH, SECTION_X, ScenarioContext,
    StorybookButtonHeightMode, StorybookButtonOptionControl, StorybookButtonOptions,
    StorybookButtonWidthMode, TEXT_SIZE, TEXT_X_OFFSET, TOGGLE_HEIGHT, TOGGLE_WIDTH,
    TOGGLE_X_OFFSET, TOGGLE_Y_OFFSET, TextRenderer, TextVerticalBox, VisualPalette,
    WIDTH_VALUE_SUFFIX, control_index, effective_height, effective_width, switch_control,
};

pub(in super::super) fn draw_controls(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    y: usize,
) -> usize {
    let height = SECTION_HEADER_HEIGHT + CONTROL_COUNT * (ROW_HEIGHT + ROW_GAP);
    canvas.fill_rect(SECTION_X, y, SECTION_WIDTH, height, palette.code_background);
    canvas.stroke_rect(SECTION_X, y, SECTION_WIDTH, height, palette.border);
    canvas.fill_rect(SECTION_X, y, SECTION_ACCENT_WIDTH, height, palette.accent);
    text.draw(
        canvas,
        "Button options",
        SECTION_X + SECTION_TITLE_X_OFFSET,
        y + SECTION_TITLE_Y_OFFSET,
        LABEL_SIZE,
        palette.text,
    );
    for control in StorybookButtonOptionControl::all() {
        draw_control(canvas, text, palette, scenario, y, control);
    }
    y + height
}

pub(super) fn draw_control(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    section_y: usize,
    control: StorybookButtonOptionControl,
) {
    let index = control_index(control);
    let row_y = section_y + FIRST_ROW_Y_OFFSET + index * (ROW_HEIGHT + ROW_GAP);
    let row = LayoutRect::new(ROW_X, row_y, ROW_WIDTH, ROW_HEIGHT);
    canvas.fill_rect(row.x, row.y, row.width, row.height, palette.panel);
    canvas.stroke_rect(row.x, row.y, row.width, row.height, palette.border);
    text.draw_centered(
        canvas,
        control.setting_name(),
        row.x + LABEL_X_OFFSET,
        TextVerticalBox::new(row.y, row.height as f32),
        LABEL_SIZE,
        palette.text,
    );
    draw_value(canvas, text, palette, scenario, row, control);
}

pub(super) fn draw_value(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    row: LayoutRect,
    control: StorybookButtonOptionControl,
) {
    let options = scenario.screen_state.button_options;
    match control {
        StorybookButtonOptionControl::Visible
        | StorybookButtonOptionControl::Disabled
        | StorybookButtonOptionControl::Focusable
        | StorybookButtonOptionControl::Border
        | StorybookButtonOptionControl::KeyboardActivation => {
            draw_toggle(canvas, palette, options, row, control)
        }
        StorybookButtonOptionControl::Label
        | StorybookButtonOptionControl::Width
        | StorybookButtonOptionControl::Height
        | StorybookButtonOptionControl::TabIndex
        | StorybookButtonOptionControl::ZIndex
        | StorybookButtonOptionControl::Command
        | StorybookButtonOptionControl::IconPosition
        | StorybookButtonOptionControl::LayoutPreset
        | StorybookButtonOptionControl::SvgSource
        | StorybookButtonOptionControl::AriaLabel => {
            draw_value_button(canvas, text, palette, scenario, row, control);
        }
    }
}

pub(super) fn draw_toggle(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    options: StorybookButtonOptions,
    row: LayoutRect,
    control: StorybookButtonOptionControl,
) {
    let enabled = match control {
        StorybookButtonOptionControl::Visible => options.visible,
        StorybookButtonOptionControl::Disabled => options.disabled,
        StorybookButtonOptionControl::Focusable => options.focusable,
        StorybookButtonOptionControl::Border => options.border,
        StorybookButtonOptionControl::KeyboardActivation => options.keyboard_activation,
        StorybookButtonOptionControl::Label
        | StorybookButtonOptionControl::Width
        | StorybookButtonOptionControl::Height
        | StorybookButtonOptionControl::TabIndex
        | StorybookButtonOptionControl::ZIndex
        | StorybookButtonOptionControl::Command
        | StorybookButtonOptionControl::IconPosition
        | StorybookButtonOptionControl::LayoutPreset
        | StorybookButtonOptionControl::SvgSource
        | StorybookButtonOptionControl::AriaLabel => false,
    };
    let x = row.x + TOGGLE_X_OFFSET;
    let y = row.y + TOGGLE_Y_OFFSET;
    switch_control::draw_switch(canvas, palette, x, y, TOGGLE_WIDTH, TOGGLE_HEIGHT, enabled);
}

pub(super) fn draw_value_button(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    row: LayoutRect,
    control: StorybookButtonOptionControl,
) {
    let x = row.x + CONTROL_X_OFFSET;
    let y = row.y + CONTROL_Y_OFFSET;
    let value = effective_setting_value(text, scenario, control);
    canvas.fill_rect(x, y, CONTROL_WIDTH, CONTROL_HEIGHT, palette.surface);
    canvas.stroke_rect(x, y, CONTROL_WIDTH, CONTROL_HEIGHT, palette.accent);
    text.draw_centered(
        canvas,
        &value,
        x + TEXT_X_OFFSET,
        TextVerticalBox::new(y, CONTROL_HEIGHT as f32),
        TEXT_SIZE,
        palette.text,
    );
}

pub(super) fn effective_setting_value(
    text: &TextRenderer,
    scenario: ScenarioContext<'_>,
    control: StorybookButtonOptionControl,
) -> String {
    let options = scenario.screen_state.button_options;
    match control {
        StorybookButtonOptionControl::Width
            if options.width_mode == StorybookButtonWidthMode::Auto =>
        {
            format!(
                "auto {}{WIDTH_VALUE_SUFFIX}",
                effective_width(text, scenario)
            )
        }
        StorybookButtonOptionControl::Height
            if options.height_mode == StorybookButtonHeightMode::Auto =>
        {
            format!("auto {}{HEIGHT_VALUE_SUFFIX}", effective_height(scenario))
        }
        _ => control.setting_value(options).to_string(),
    }
}
