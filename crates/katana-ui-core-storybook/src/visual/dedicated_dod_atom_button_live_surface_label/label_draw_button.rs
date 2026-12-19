use super::{
    BASIC_PRESET_INDEX, BUTTON_LABEL_ICON_OFFSET, BUTTON_LABEL_SIZE, BUTTON_PADDING_X,
    ButtonLiveKind, CLASSIC_PRESET_INDEX, Canvas, ICON_SIZE, Rect, ScenarioContext, TextRenderer,
    TextVerticalBox, VisualPalette, centered_label_x, common, draw_center_icon,
    draw_external_svg_marker, metrics,
};

pub(in crate::visual) fn draw_button_label(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    rect: Rect,
    label: &str,
    kind: ButtonLiveKind,
) {
    if !scenario.screen_state.button_options.visible {
        draw_invisible_label(canvas, text, palette, rect);
        return;
    }
    let text_color = label_color(palette, scenario, kind);
    if !kind.has_visible_label() {
        draw_center_icon(canvas, rect, text_color);
        draw_icon_only_label_marker(canvas, palette, scenario, rect);
        draw_external_svg_marker(canvas, palette, scenario, rect);
        draw_aria_label_marker(canvas, palette, scenario, rect);
        return;
    }
    draw_optional_icon(canvas, rect, scenario, kind, text_color);
    draw_external_svg_marker(canvas, palette, scenario, rect);
    draw_aria_label_marker(canvas, palette, scenario, rect);
    let label_width = measure_button_label_width(text, label);
    text.draw_centered(
        canvas,
        label,
        centered_label_x(rect, label_width, scenario, kind.has_icon()),
        TextVerticalBox::new(rect.y, rect.height as f32),
        BUTTON_LABEL_SIZE,
        text_color,
    );
}

pub(in crate::visual) fn measure_button_label_width(text: &TextRenderer, label: &str) -> usize {
    text.measure_width(label, BUTTON_LABEL_SIZE)
}

pub(super) fn draw_invisible_label(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    rect: Rect,
) {
    text.draw_centered(
        canvas,
        "visible=false",
        rect.x + BUTTON_PADDING_X / metrics::PX_2,
        TextVerticalBox::new(rect.y, rect.height as f32),
        BUTTON_LABEL_SIZE,
        palette.muted,
    );
}

pub(super) fn draw_optional_icon(
    canvas: &mut Canvas,
    rect: Rect,
    scenario: ScenarioContext<'_>,
    kind: ButtonLiveKind,
    color: u32,
) {
    if !kind.has_icon() {
        return;
    }
    let icon_x = if scenario.screen_state.button_options.icon_trailing() {
        rect.x
            + rect
                .width
                .saturating_sub(BUTTON_LABEL_ICON_OFFSET + ICON_SIZE)
    } else {
        rect.x + BUTTON_LABEL_ICON_OFFSET
    };
    common::cross_icon(
        canvas,
        icon_x,
        rect.y + (rect.height - ICON_SIZE) / metrics::PX_2,
        ICON_SIZE,
        color,
    );
}

pub(super) fn label_color(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    kind: ButtonLiveKind,
) -> u32 {
    if scenario.screen_state.button_options.disabled {
        return palette.muted;
    }
    if matches!(kind, ButtonLiveKind::TextButton) {
        return text_button_label_color(palette, scenario);
    }
    if scenario.screen_state.has_settings_override() {
        return palette.text;
    }
    if scenario.screen_state.is_button_pressed() {
        return palette.background;
    }
    if matches!(
        scenario.preset_index,
        CLASSIC_PRESET_INDEX | BASIC_PRESET_INDEX
    ) {
        return palette.text;
    }
    palette.background
}

pub(super) fn text_button_label_color(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> u32 {
    if scenario.screen_state.is_button_pressed() {
        return common::SUCCESS;
    }
    palette.accent
}

pub(super) fn draw_icon_only_label_marker(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    rect: Rect,
) {
    if !scenario.screen_state.button_options.japanese_label {
        return;
    }
    canvas.fill_rect(
        rect.x + rect.width.saturating_sub(metrics::PX_14),
        rect.y + rect.height.saturating_sub(metrics::PX_10),
        metrics::PX_10,
        metrics::PX_3,
        palette.background,
    );
}

pub(super) fn draw_aria_label_marker(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    rect: Rect,
) {
    if !scenario.screen_state.button_options.aria_label {
        return;
    }
    canvas.fill_rect(
        rect.x + metrics::PX_4,
        rect.y + metrics::PX_4,
        metrics::PX_6,
        metrics::PX_3,
        palette.selection,
    );
}
