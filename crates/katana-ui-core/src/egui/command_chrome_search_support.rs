use super::super::command_chrome_search_interaction::{
    apply_text_events, bounds, query_key_events,
};
use super::super::command_chrome_search_paint::SearchControlPaintSource;
use super::super::command_chrome_types::{
    EguiCommandChromeError, EguiCommandChromeSearchControlFrame,
    EguiCommandChromeSearchFrameRecord, EguiCommandChromeSearchStyle, SearchSurfaceState,
};
use super::SearchInputState;
use crate::egui::text_surface::{
    EguiTextSurfaceAdapter, EguiTextSurfaceInputPolicy, EguiTextSurfaceOutput,
};
use crate::molecule::command_chrome::{CommandChromeSearchEvent, CommandChromeSearchStrip};
use crate::text_surface::{TextSurface, TextSurfaceEvent};

pub(super) struct SearchStripRender {
    pub(super) query: EguiTextSurfaceOutput,
    pub(super) replace: Option<EguiTextSurfaceOutput>,
    pub(super) controls: Vec<EguiCommandChromeSearchControlFrame>,
    pub(super) control_events: Vec<CommandChromeSearchEvent>,
    pub(super) control_paint_sources: Vec<SearchControlPaintSource>,
}

impl SearchStripRender {
    pub(super) fn from_tuple(
        value: (
            EguiTextSurfaceOutput,
            Option<EguiTextSurfaceOutput>,
            Vec<EguiCommandChromeSearchControlFrame>,
            Vec<CommandChromeSearchEvent>,
            Vec<SearchControlPaintSource>,
        ),
    ) -> Self {
        let (query, replace, controls, control_events, control_paint_sources) = value;
        Self {
            query,
            replace,
            controls,
            control_events,
            control_paint_sources,
        }
    }
}

pub(super) fn search_events(
    ui: &egui::Ui,
    strip: &mut CommandChromeSearchStrip,
    surfaces: &SearchSurfaceState,
    document_text_input_focused: bool,
    input_state: SearchInputState,
    rendered: &SearchStripRender,
) -> (Vec<CommandChromeSearchEvent>, Vec<TextSurfaceEvent>) {
    let mut text_events = rendered.query.events.clone();
    let mut events = apply_text_events(strip, &rendered.query.events, true);
    if let Some(replace) = &rendered.replace {
        text_events.extend(replace.events.clone());
        events.extend(apply_text_events(strip, &replace.events, false));
    }
    events.extend(rendered.control_events.clone());
    events.extend(query_key_events(
        ui,
        strip,
        input_state.query_was_focused || surfaces.query.state().text_area.focused,
        document_text_input_focused
            || input_state.replace_was_focused
            || surfaces.replace.state().text_area.focused,
        input_state.raw_ime_event,
    ));
    (events, text_events)
}

pub(super) fn search_record(
    start: egui::Pos2,
    surfaces: &SearchSurfaceState,
    rendered: &SearchStripRender,
) -> EguiCommandChromeSearchFrameRecord {
    EguiCommandChromeSearchFrameRecord {
        bounds: bounds(
            start,
            &rendered.query.record.frame.content_bounds,
            rendered.replace.as_ref(),
            &rendered.controls,
        ),
        query: rendered.query.record.clone(),
        replace: rendered
            .replace
            .as_ref()
            .map(|output| output.record.clone()),
        controls: rendered.controls.clone(),
        focused_target: focused_target(surfaces),
        layers: search_layers(),
    }
}

pub(super) fn show_input(
    ui: &mut egui::Ui,
    adapter: &mut EguiTextSurfaceAdapter,
    surface: &mut TextSurface,
    style: &EguiCommandChromeSearchStyle,
    policy: &EguiTextSurfaceInputPolicy,
) -> Result<EguiTextSurfaceOutput, EguiCommandChromeError> {
    ui.allocate_ui_with_layout(
        egui::vec2(style.input_width_px as f32, style.input_height_px as f32),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            adapter.show_with_input_policy_unpainted(
                ui,
                surface,
                &style.input_raster,
                &style.input_paint,
                policy,
            )
        },
    )
    .inner
    .map_err(Into::into)
}

fn focused_target(surfaces: &SearchSurfaceState) -> Option<String> {
    let query = &surfaces.query.state().text_area;
    let replace = &surfaces.replace.state().text_area;
    query
        .focused
        .then(|| query.state_id.as_str().to_string())
        .or_else(|| {
            replace
                .focused
                .then(|| replace.state_id.as_str().to_string())
        })
}

fn search_layers() -> Vec<super::super::command_chrome_types::EguiCommandChromeDrawLayer> {
    use super::super::command_chrome_types::EguiCommandChromeDrawLayer;
    vec![
        EguiCommandChromeDrawLayer::PanelFill,
        EguiCommandChromeDrawLayer::ActionFill,
        EguiCommandChromeDrawLayer::IconTexture,
        EguiCommandChromeDrawLayer::TextTexture,
        EguiCommandChromeDrawLayer::FocusRing,
    ]
}
