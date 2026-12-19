use super::{
    Canvas, FIELD_HEIGHT, FIELD_WIDTH, FIELD_Y, INPUT_CLEAR_ACTION_PRESET_INDEX,
    INPUT_INVALID_PRESET_INDEX, INPUT_THEME_PRESET_INDEX, LABEL_SIZE, ScenarioContext,
    TextInputFieldSpec, TextRenderer, TextVerticalBox, VisualPalette, chrome_for_preset, common,
    dedicated_dod_form_input_live_caret, dedicated_dod_form_input_live_text_input_clear,
    draw_chips, draw_leading_slot, draw_status, draw_trailing_icon_buttons, input_value,
    search_field_rect, text_input_text_clip_width, text_input_text_x,
};

pub(in super::super) fn input(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    common::frame(canvas, text, palette, x, y, "Input / TextInput");
    draw_input_field(
        canvas,
        text,
        palette,
        TextInputFieldSpec {
            scenario,
            x,
            y,
            value: input_value(scenario),
            chrome: chrome_for_preset(scenario.preset_index),
        },
    );
    draw_status(canvas, text, palette, scenario, x, y);
    draw_chips(canvas, text, palette, x, y, ["IME", "emoji", "invalid"]);
}

pub(super) fn draw_input_field(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    field: TextInputFieldSpec<'_>,
) {
    let border = if field.scenario.preset_index == INPUT_INVALID_PRESET_INDEX {
        common::DANGER
    } else if field.scenario.screen_state.preview_hovered {
        palette.hover_border
    } else if field.scenario.screen_state.has_widget_action() {
        palette.accent
    } else {
        palette.border
    };
    let fill = if field.chrome.readonly {
        palette.code_background
    } else if field.scenario.preset_index == INPUT_THEME_PRESET_INDEX {
        palette.background
    } else {
        palette.surface
    };
    let rect = search_field_rect(field.x, field.y);
    canvas.fill_rect(rect.x, rect.y, FIELD_WIDTH, FIELD_HEIGHT, fill);
    canvas.stroke_rect(rect.x, rect.y, FIELD_WIDTH, FIELD_HEIGHT, border);
    draw_leading_slot(canvas, palette, field.x, field.y, field.chrome.leading_slot);
    draw_trailing_icon_buttons(
        canvas,
        text,
        palette,
        field.x,
        field.y,
        field.chrome.trailing_icon_buttons,
        field
            .scenario
            .screen_state
            .hovered_text_input_icon_button_index,
    );
    if clear_action_visible(field.scenario.preset_index) {
        dedicated_dod_form_input_live_text_input_clear::draw_clear_action(
            canvas,
            text,
            palette,
            field.x,
            field.y,
            field.scenario.screen_state.hovered_text_input_clear_action,
        );
    }
    draw_field_value(canvas, text, palette, field);
    draw_text_input_caret(canvas, text, palette, field);
}

pub(super) fn draw_field_value(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    field: TextInputFieldSpec<'_>,
) {
    let text_x = text_input_text_x(field.x, field.chrome.leading_slot_reserved());
    let clip_width = text_input_text_clip_width(
        field.chrome.leading_slot_reserved(),
        field.chrome.trailing_icon_buttons,
        clear_action_visible(field.scenario.preset_index),
    );
    let (label, color) = if field.value.is_empty() {
        (field.chrome.placeholder.unwrap_or_default(), palette.muted)
    } else {
        (field.value, palette.text)
    };
    canvas.with_clip(
        text_x,
        field.y + FIELD_Y,
        clip_width,
        FIELD_HEIGHT,
        &mut |canvas| {
            text.draw_centered(
                canvas,
                label,
                text_x,
                TextVerticalBox::new(field.y + FIELD_Y, FIELD_HEIGHT as f32),
                LABEL_SIZE,
                color,
            );
        },
    );
}

pub(super) fn draw_text_input_caret(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    field: TextInputFieldSpec<'_>,
) {
    if field.chrome.readonly {
        return;
    }
    if !field
        .scenario
        .screen_state
        .text_input_focused_for(field.scenario.selected_instance_id)
        || !field
            .scenario
            .screen_state
            .text_input_caret_visible_for(field.scenario.selected_instance_id)
    {
        return;
    }
    let value_width = text.measure_width(field.value, LABEL_SIZE);
    let rect = dedicated_dod_form_input_live_caret::text_input_caret_rect_with_layout(
        text_input_text_x(field.x, field.chrome.leading_slot_reserved()),
        field.y,
        text_input_text_clip_width(
            field.chrome.leading_slot_reserved(),
            field.chrome.trailing_icon_buttons,
            clear_action_visible(field.scenario.preset_index),
        ),
        value_width,
    );
    canvas.fill_rect(rect.x, rect.y, rect.width, rect.height, palette.accent);
}

pub(super) fn clear_action_visible(preset_index: usize) -> bool {
    preset_index == INPUT_CLEAR_ACTION_PRESET_INDEX
}
