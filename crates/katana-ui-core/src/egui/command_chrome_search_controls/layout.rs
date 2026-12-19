use super::{
    CommandChromeRasterStyle, CommandChromeSearchStrip, ControlSpec, EguiCommandChromeAdapter,
    EguiCommandChromeError, EguiCommandChromeSearchStyle, RenderedRaster, ReplaceMode,
    SEARCH_INPUT_FRAME_HEIGHT_PX, SearchControlsOutput, SearchLayoutMetrics, UiRect, show_control,
    specs,
};

impl EguiCommandChromeAdapter {
    pub(crate) fn measure_search_layout(
        &mut self,
        ui: &egui::Ui,
        strip: &CommandChromeSearchStrip,
        raster_style: &CommandChromeRasterStyle,
        search_style: &EguiCommandChromeSearchStyle,
        available_width: f32,
    ) -> Result<SearchLayoutMetrics, EguiCommandChromeError> {
        measure_layout(self, ui, strip, raster_style, search_style, available_width)
    }
}

pub(super) fn measure_layout(
    adapter: &mut EguiCommandChromeAdapter,
    ui: &egui::Ui,
    strip: &CommandChromeSearchStrip,
    raster_style: &CommandChromeRasterStyle,
    search_style: &EguiCommandChromeSearchStyle,
    available_width: f32,
) -> Result<SearchLayoutMetrics, EguiCommandChromeError> {
    let input_count = if strip.replace_mode_model() == ReplaceMode::Hidden {
        1
    } else {
        2
    };
    let gap = search_style.gap_px as f32;
    let input_width = search_style.input_width_px as f32;
    let mut row_height = search_style
        .input_height_px
        .saturating_add(SEARCH_INPUT_FRAME_HEIGHT_PX);
    let mut control_widths = Vec::new();
    for spec in specs(strip) {
        let raster = raster(adapter, ui, &spec, raster_style)?;
        let width = raster.width + search_style.control_padding_px.saturating_mul(2);
        let height = raster.height + search_style.control_padding_px.saturating_mul(2);
        row_height = row_height.max(height);
        control_widths.push(width as f32);
    }
    let rows = rows_for_layout(
        available_width,
        input_count,
        input_width,
        gap,
        &control_widths,
    );
    Ok(SearchLayoutMetrics {
        rows,
        row_height,
        row_gap: search_style.gap_px,
    })
}

pub(super) fn rows_for_layout(
    available_width: f32,
    input_count: usize,
    input_width: f32,
    gap: f32,
    control_widths: &[f32],
) -> u32 {
    let available_width = available_width.max(0.0);
    let mut remaining = available_width;
    let mut rows: u32 = 1;
    let mut row_has_item = false;
    for width in std::iter::repeat_n(input_width, input_count).chain(control_widths.iter().copied())
    {
        if width > remaining && row_has_item {
            rows = rows.saturating_add(1);
            remaining = available_width;
        }
        remaining = (remaining - width - gap).max(0.0);
        row_has_item = true;
    }
    rows
}

pub(in super::super) fn show_controls(
    adapter: &mut EguiCommandChromeAdapter,
    ui: &mut egui::Ui,
    strip: &mut CommandChromeSearchStrip,
    raster_style: &CommandChromeRasterStyle,
    search_style: &EguiCommandChromeSearchStyle,
) -> Result<SearchControlsOutput, EguiCommandChromeError> {
    let specs = specs(strip);
    let state_id = strip.state_id_model().as_str().to_string();
    let mut frames = Vec::new();
    let mut events = Vec::new();
    let mut paint_sources = Vec::new();
    let mut failure = None;
    ui.spacing_mut().item_spacing =
        egui::vec2(search_style.gap_px as f32, search_style.gap_px as f32);
    for spec in specs {
        if failure.is_some() {
            break;
        }
        match show_control(adapter, ui, &state_id, &spec, raster_style, search_style) {
            Ok((frame, clicked, paint_source)) => {
                if clicked && let Some(action) = spec.action {
                    events.extend(strip.apply_action(action));
                }
                frames.push(frame);
                paint_sources.push(paint_source);
            }
            Err(error) => failure = Some(error),
        }
    }
    failure.map_or_else(|| Ok((frames, events, paint_sources)), Err)
}

pub(super) fn allocate_control(
    ui: &mut egui::Ui,
    state_id: &str,
    spec: &ControlSpec,
    raster: &RenderedRaster,
    search_style: &EguiCommandChromeSearchStyle,
) -> (UiRect, egui::Response, String) {
    let size = egui::vec2(
        (raster.width + search_style.control_padding_px.saturating_mul(2)) as f32,
        (raster.height + search_style.control_padding_px.saturating_mul(2)) as f32,
    );
    let control_id = format!("{state_id}:{}", spec.id);
    let (_, rect) = ui.allocate_space(size);
    let response = ui.interact(
        rect,
        ui.scope_id().with(control_id.as_str()),
        egui::Sense::click(),
    );
    let bounds = ui_rect(rect);
    (bounds, response, control_id)
}

pub(super) fn raster(
    adapter: &mut EguiCommandChromeAdapter,
    ui: &egui::Ui,
    spec: &ControlSpec,
    style: &CommandChromeRasterStyle,
) -> Result<RenderedRaster, EguiCommandChromeError> {
    match spec.icon.as_ref() {
        Some(icon) => adapter.raster_icon(icon, style, ui.ctx().pixels_per_point()),
        None => adapter.raster_label(&spec.text.visible, style, ui.ctx().pixels_per_point()),
    }
}

pub(super) fn ui_rect(rect: egui::Rect) -> UiRect {
    UiRect::new(
        rect.min.x.round() as i32,
        rect.min.y.round() as i32,
        rect.width().round().max(0.0) as u32,
        rect.height().round().max(0.0) as u32,
    )
}
