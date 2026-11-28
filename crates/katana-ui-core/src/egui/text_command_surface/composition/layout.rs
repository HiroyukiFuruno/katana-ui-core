//! Retained child row measurement and editor body reservation.
use super::{
    EguiTextCommandSurface, EguiTextCommandSurfaceAdapter, EguiTextCommandSurfaceError,
    TextCommandSurfaceStyle,
};
const SEARCH_INPUT_FRAME_HEIGHT_PX: u32 = 4;
const SOURCE_ADDRESS_HEIGHT_PX: f32 = 36.0;
const STATUS_BAR_HEIGHT_PX: f32 = 28.0;
const DIAGNOSTICS_LIST_HEIGHT_PX: f32 = 166.0;

pub(super) struct CompositionPresence {
    pub tab_strip: bool,
    pub status_bar: bool,
    pub diagnostics_list: bool,
}
struct Heights {
    tab_strip: f32,
    source: f32,
    toolbar: f32,
    search: f32,
    status: f32,
    diagnostics: f32,
}
pub(super) struct CompositionLayout {
    pub root: egui::Rect,
    pub tab_strip_rect: egui::Rect,
    pub source_address_rect: egui::Rect,
    pub toolbar_rect: egui::Rect,
    pub body_rect: egui::Rect,
    pub search_rect: egui::Rect,
    pub diagnostics_rect: egui::Rect,
    pub status_rect: egui::Rect,
    pub search_visible: bool,
}
impl EguiTextCommandSurfaceAdapter {
    pub(super) fn measure_composition(
        &mut self,
        ui: &egui::Ui,
        surface: &EguiTextCommandSurface,
        style: &TextCommandSurfaceStyle,
        presence: CompositionPresence,
    ) -> Result<CompositionLayout, EguiTextCommandSurfaceError> {
        let search_visible = surface.search.is_some() && !surface.search_closed_by_interaction;
        let heights = self.measure_heights(ui, surface, style, presence, search_visible)?;
        Ok(CompositionLayout::rows(
            ui.available_rect_before_wrap(),
            heights,
            search_visible,
        ))
    }
    fn measure_heights(
        &mut self,
        ui: &egui::Ui,
        surface: &EguiTextCommandSurface,
        style: &TextCommandSurfaceStyle,
        presence: CompositionPresence,
        search_visible: bool,
    ) -> Result<Heights, EguiTextCommandSurfaceError> {
        let toolbar = surface
            .toolbar
            .as_ref()
            .map(|toolbar| {
                self.chrome
                    .measure_toolbar(ui, toolbar, &style.chrome_raster)
                    .map(|size| size.height.max(1) as f32)
            })
            .transpose()?
            .unwrap_or(0.0);
        Ok(Heights {
            tab_strip: if presence.tab_strip {
                super::super::tab_strip_retained::TAB_STRIP_HEIGHT_PX
            } else {
                0.0
            },
            source: if surface.source_address.is_some() {
                SOURCE_ADDRESS_HEIGHT_PX
            } else {
                0.0
            },
            toolbar,
            search: if search_visible {
                style
                    .search
                    .input_height_px
                    .saturating_add(SEARCH_INPUT_FRAME_HEIGHT_PX)
                    .max(1) as f32
            } else {
                0.0
            },
            status: if presence.status_bar {
                STATUS_BAR_HEIGHT_PX
            } else {
                0.0
            },
            diagnostics: if presence.diagnostics_list {
                DIAGNOSTICS_LIST_HEIGHT_PX
            } else {
                0.0
            },
        })
    }
}
impl CompositionLayout {
    fn rows(root: egui::Rect, heights: Heights, search_visible: bool) -> Self {
        let mut top = root.top();
        let tab_strip_rect = row(root, &mut top, heights.tab_strip);
        let source_address_rect = row(root, &mut top, heights.source);
        let toolbar_rect = row(root, &mut top, heights.toolbar);
        let body_height = (root.height()
            - heights.tab_strip
            - heights.source
            - heights.toolbar
            - heights.search
            - heights.status
            - heights.diagnostics)
            .max(1.0);
        let body_rect = row(root, &mut top, body_height);
        let search_rect = row(root, &mut top, heights.search);
        let diagnostics_rect = row(root, &mut top, heights.diagnostics);
        let status_rect = row(root, &mut top, heights.status);
        Self {
            root,
            tab_strip_rect,
            source_address_rect,
            toolbar_rect,
            body_rect,
            search_rect,
            diagnostics_rect,
            status_rect,
            search_visible,
        }
    }
}
fn row(root: egui::Rect, top: &mut f32, height: f32) -> egui::Rect {
    let rect = egui::Rect::from_min_size(
        egui::pos2(root.left(), *top),
        egui::vec2(root.width(), height),
    );
    *top = rect.bottom();
    rect
}
