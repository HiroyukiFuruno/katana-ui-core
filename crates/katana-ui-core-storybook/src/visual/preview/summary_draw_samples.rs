use super::{
    Canvas, PREVIEW_META_SIZE, PREVIEW_META_Y, PREVIEW_TITLE_SIZE, PREVIEW_TITLE_Y, PREVIEW_X,
    RenderContext, SUMMARY_COUNT, SUMMARY_HEIGHT, SUMMARY_PADDING_X, SUMMARY_SIZE,
    SUMMARY_TOOLTIP_CHAR_WIDTH, SUMMARY_TOOLTIP_HEIGHT, SUMMARY_TOOLTIP_MAX_WIDTH,
    SUMMARY_TOOLTIP_MIN_WIDTH, SUMMARY_TOOLTIP_PADDING_X, SUMMARY_TOOLTIP_Y_GAP, SUMMARY_Y,
    ScenarioContext, SummarySample, TextVerticalBox, UiNode, is_button_page, panel_child,
    preset_label, preset_tabs, preview_detail, preview_meta, short_value, summary_control_rect,
};

pub(in super::super) fn draw(
    canvas: &mut Canvas,
    root: &UiNode,
    render: RenderContext<'_>,
    scenario: ScenarioContext<'_>,
) {
    draw_header(canvas, render, scenario);
    draw_summary_controls(canvas, render, scenario);
    if let Some(preview) = panel_child(root, "Preview") {
        preset_tabs::draw(canvas, render, scenario);
        preview_detail::draw_selected_hero(canvas, render, preview, scenario);
    }
}

pub(in super::super) fn draw_overlay(
    canvas: &mut Canvas,
    render: RenderContext<'_>,
    scenario: ScenarioContext<'_>,
) {
    let samples = summary_samples(scenario);
    draw_summary_tooltip(canvas, render, scenario, &samples);
}

pub(super) fn draw_header(
    canvas: &mut Canvas,
    render: RenderContext<'_>,
    scenario: ScenarioContext<'_>,
) {
    render.text.draw(
        canvas,
        &format!("Storybook Panel / {}", scenario.selected_page),
        PREVIEW_X,
        PREVIEW_TITLE_Y,
        PREVIEW_TITLE_SIZE,
        render.palette.text,
    );
    render.text.draw(
        canvas,
        preview_meta(scenario),
        PREVIEW_X,
        PREVIEW_META_Y,
        PREVIEW_META_SIZE,
        render.palette.muted,
    );
}

pub(super) fn draw_summary_controls(
    canvas: &mut Canvas,
    render: RenderContext<'_>,
    scenario: ScenarioContext<'_>,
) {
    let samples = summary_samples(scenario);
    for (index, sample) in samples.iter().enumerate().take(SUMMARY_COUNT) {
        let rect = summary_control_rect(index);
        canvas.stroke_rect(
            rect.x,
            rect.y,
            rect.width,
            rect.height,
            render.palette.border,
        );
        render.text.draw_centered(
            canvas,
            &sample.visible,
            rect.x + SUMMARY_PADDING_X,
            TextVerticalBox::new(SUMMARY_Y, SUMMARY_HEIGHT as f32),
            SUMMARY_SIZE,
            render.palette.muted,
        );
    }
}

pub(super) fn summary_samples(scenario: ScenarioContext<'_>) -> [SummarySample; SUMMARY_COUNT] {
    let preset = preset_label(scenario);
    let values = [
        format!("preset {preset}"),
        format!("state {}", scenario.screen_state.state_label),
        format!("setting {}", setting_summary(scenario, preset)),
        format!("count {}", scenario.screen_state.action_count),
    ];
    values.map(|full| SummarySample {
        visible: short_value(&full),
        full,
    })
}

pub(super) fn setting_summary(scenario: ScenarioContext<'_>, preset: &str) -> String {
    if scenario.screen_state.last_setting != "none" {
        return format!(
            "{}={}",
            scenario.screen_state.last_setting, scenario.screen_state.last_setting_value
        );
    }
    if is_button_page(scenario.selected_page) {
        return format!("layout={preset}");
    }
    "none".to_string()
}

pub(super) fn draw_summary_tooltip(
    canvas: &mut Canvas,
    render: RenderContext<'_>,
    scenario: ScenarioContext<'_>,
    samples: &[SummarySample; SUMMARY_COUNT],
) {
    let Some(index) = scenario.screen_state.hovered_summary_index else {
        return;
    };
    let Some(sample) = samples.get(index) else {
        return;
    };
    if sample.visible == sample.full {
        return;
    }
    let source = summary_control_rect(index);
    let width = tooltip_width(&sample.full);
    let y = source.bottom() + SUMMARY_TOOLTIP_Y_GAP;
    canvas.fill_rect(
        source.x,
        y,
        width,
        SUMMARY_TOOLTIP_HEIGHT,
        render.palette.surface,
    );
    canvas.stroke_rect(
        source.x,
        y,
        width,
        SUMMARY_TOOLTIP_HEIGHT,
        render.palette.accent,
    );
    render.text.draw_centered(
        canvas,
        &sample.full,
        source.x + SUMMARY_TOOLTIP_PADDING_X,
        TextVerticalBox::new(y, SUMMARY_TOOLTIP_HEIGHT as f32),
        SUMMARY_SIZE,
        render.palette.text,
    );
}

pub(super) fn tooltip_width(value: &str) -> usize {
    let content_width = value.chars().count() * SUMMARY_TOOLTIP_CHAR_WIDTH;
    (content_width + SUMMARY_TOOLTIP_PADDING_X * 2)
        .clamp(SUMMARY_TOOLTIP_MIN_WIDTH, SUMMARY_TOOLTIP_MAX_WIDTH)
}

#[cfg(test)]
pub(in super::super) fn summary_visible_samples_for_test(
    scenario: ScenarioContext<'_>,
) -> [String; SUMMARY_COUNT] {
    summary_samples(scenario).map(|sample| sample.visible)
}

#[cfg(test)]
pub(in super::super) fn summary_full_samples_for_test(
    scenario: ScenarioContext<'_>,
) -> [String; SUMMARY_COUNT] {
    summary_samples(scenario).map(|sample| sample.full)
}
