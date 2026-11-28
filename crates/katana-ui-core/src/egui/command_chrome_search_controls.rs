use super::command_chrome_interaction::publish_labeled_button_accesskit;
use super::command_chrome_search_paint::{SearchControlPaintSource, SearchControlPaintState};
use super::command_chrome_types::{
    CommandChromeRasterStyle, EguiCommandChromeAdapter, EguiCommandChromeError,
    EguiCommandChromeSearchControlFrame, EguiCommandChromeSearchStyle, RenderedRaster,
};
use crate::molecule::command_chrome::{CommandChromeSearchEvent, CommandChromeSearchStrip};
use crate::render_model::UiRect;

#[path = "command_chrome_search_control_specs.rs"]
mod specs;
use specs::{ControlSpec, specs};

type SearchControlsOutput = (
    Vec<EguiCommandChromeSearchControlFrame>,
    Vec<CommandChromeSearchEvent>,
    Vec<SearchControlPaintSource>,
);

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
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = search_style.gap_px as f32;
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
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
        });
    });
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
    let (rect, response) = ui
        .push_id(&control_id, |ui| {
            ui.allocate_exact_size(size, egui::Sense::click())
        })
        .inner;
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
