use super::command_chrome_interaction::publish_labeled_button_accesskit;
use super::command_chrome_search_paint::{SearchControlPaintSource, SearchControlPaintState};
use super::command_chrome_types::{
    CommandChromeRasterStyle, EguiCommandChromeAdapter, EguiCommandChromeError,
    EguiCommandChromeSearchControlFrame, EguiCommandChromeSearchStyle, RenderedRaster,
};
use crate::molecule::command_chrome::{CommandChromeSearchEvent, CommandChromeSearchStrip};
use crate::molecule::structured::ReplaceMode;
use crate::render_model::UiRect;

const SEARCH_INPUT_FRAME_HEIGHT_PX: u32 = 4;

#[path = "command_chrome_search_control_specs.rs"]
mod specs;
use specs::{ControlSpec, specs};

type SearchControlsOutput = (
    Vec<EguiCommandChromeSearchControlFrame>,
    Vec<CommandChromeSearchEvent>,
    Vec<SearchControlPaintSource>,
);

pub(crate) struct SearchLayoutMetrics {
    pub(crate) rows: u32,
    pub(crate) row_height: u32,
    pub(crate) row_gap: u32,
}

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

fn measure_layout(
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

fn rows_for_layout(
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

pub(super) fn show_controls(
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

fn show_control(
    adapter: &mut EguiCommandChromeAdapter,
    ui: &mut egui::Ui,
    state_id: &str,
    spec: &ControlSpec,
    raster_style: &CommandChromeRasterStyle,
    search_style: &EguiCommandChromeSearchStyle,
) -> Result<
    (
        EguiCommandChromeSearchControlFrame,
        bool,
        SearchControlPaintSource,
    ),
    EguiCommandChromeError,
> {
    let raster = raster(adapter, ui, spec, raster_style)?;
    let (bounds, response, control_id) =
        allocate_control(ui, state_id, spec, &raster, search_style);
    publish_control_accesskit(ui, &response, spec, bounds, &control_id);
    let frame = EguiCommandChromeSearchControlFrame {
        control_id: control_id.clone(),
        bounds,
        raster_identity: raster.identity.clone(),
        disabled: !spec.enabled,
        active: spec.active,
    };
    let paint_source = SearchControlPaintSource::new(
        bounds,
        raster,
        control_paint_state(spec, search_style, response.hovered()),
    );
    Ok((
        frame,
        response.clicked() && spec.enabled && spec.action.is_some(),
        paint_source,
    ))
}

fn allocate_control(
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

fn publish_control_accesskit(
    ui: &egui::Ui,
    response: &egui::Response,
    spec: &ControlSpec,
    bounds: UiRect,
    control_id: &str,
) {
    if spec.action.is_some() {
        publish_labeled_button_accesskit(
            ui,
            response.id,
            &spec.text.accessibility_label,
            !spec.enabled,
            bounds,
            control_id,
            crate::egui::text_command_surface::accesskit_evidence::AccessKitTargetClass::SearchControl,
        );
    } else {
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_role(egui::accesskit::Role::Label);
            node.set_value(spec.text.accessibility_label.as_str());
        });
    }
}

fn control_paint_state(
    spec: &ControlSpec,
    search_style: &EguiCommandChromeSearchStyle,
    hovered: bool,
) -> SearchControlPaintState {
    SearchControlPaintState {
        icon: spec.icon.is_some(),
        action: spec.action.is_some(),
        disabled: !spec.enabled,
        active: spec.active,
        active_rgba: search_style.active_control_rgba,
        hovered,
        padding_px: search_style.control_padding_px,
    }
}

fn raster(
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

fn ui_rect(rect: egui::Rect) -> UiRect {
    UiRect::new(
        rect.min.x.round() as i32,
        rect.min.y.round() as i32,
        rect.width().round().max(0.0) as u32,
        rect.height().round().max(0.0) as u32,
    )
}

#[cfg(test)]
mod tests {
    use super::rows_for_layout;

    const GAP: f32 = 6.0;
    const INPUT_WIDTH: f32 = 190.0;
    const CONTROL_WIDTH: f32 = 100.0;

    #[test]
    fn wide_search_without_replace_stays_on_one_row() {
        let controls = [CONTROL_WIDTH; 8];
        assert_eq!(1, rows_for_layout(1280.0, 1, INPUT_WIDTH, GAP, &controls));
    }

    #[test]
    fn narrow_search_with_replace_wraps_all_controls() {
        let controls = [CONTROL_WIDTH; 8];
        assert_eq!(3, rows_for_layout(420.0, 2, INPUT_WIDTH, GAP, &controls));
    }

    #[test]
    fn search_inputs_wrap_before_controls_when_both_do_not_fit() {
        let controls = [CONTROL_WIDTH; 8];
        assert_eq!(6, rows_for_layout(250.0, 2, INPUT_WIDTH, GAP, &controls));
    }
}
