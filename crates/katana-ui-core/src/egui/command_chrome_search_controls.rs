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

#[cfg(test)]
#[path = "command_chrome_search_controls/tests.rs"]
mod tests;

#[path = "command_chrome_search_controls/layout.rs"]
mod layout;
#[cfg(test)]
use layout::rows_for_layout;
pub(super) use layout::show_controls;
use layout::{allocate_control, raster};
