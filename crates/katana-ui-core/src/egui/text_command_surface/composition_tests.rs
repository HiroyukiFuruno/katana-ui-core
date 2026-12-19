use super::super::tab_strip_retained::TabStripRetainedState;

use super::super::{
    TabStripCorrelation, TabStripProjection, TabStripProjectionLease, TabStripTabDescriptor,
    TabStripTabTarget, TabStripText,
};

use super::*;

use crate::atom::TextArea;

use crate::molecule::command_chrome::{
    CommandChromeSearchStrip, CommandChromeText, SearchControlStrings, SearchResultSummaryTemplate,
};

use crate::molecule::structured::SearchControlStrip;

use crate::text_raster::{PlatformFontCatalog, PlatformTextRasterConfig};

use crate::text_surface::{TextSurface, TextSurfaceProps, TextSurfaceViewport};

use std::sync::Arc;

#[test]
fn root_composition_propagates_a_real_tab_strip_raster_failure() {
    let mut tab_strip = oversized_tab_strip();
    let mut adapter =
        EguiTextCommandSurfaceAdapter::with_text_raster_config(PlatformTextRasterConfig::default())
            .expect("adapter");
    let mut surface = EguiTextCommandSurface::new(TextSurface::new(TextSurfaceProps::new(
        TextArea::new("composition-tab-strip").value("body"),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 320, 180),
    )));
    let style = TextCommandSurfaceStyle::standard().expect("style");
    let context = egui::Context::default();
    let mut result = None;

    crate::egui::run_ui_discard(
        &context,
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(320.0, 180.0),
            )),
            ..egui::RawInput::default()
        },
        |ui| {
            result = Some(adapter.show_with_tab_strip(
                ui,
                &mut surface,
                &style,
                Some(&mut tab_strip),
                None,
                None,
                None,
                None,
            ));
        },
    );

    assert!(matches!(
        result.expect("root composition result"),
        Err(EguiTextCommandSurfaceError::TabStrip { message })
            if message.contains("raster")
    ));
}

fn oversized_tab_strip() -> TabStripRetainedState {
    const OVERSIZED_LABEL_LENGTH: usize = 2048;
    let config = PlatformTextRasterConfig::default();
    let projection = TabStripProjection::new(
        1,
        TabStripCorrelation::from_opaque_bytes(b"composition-tab"),
    )
    .tab(TabStripTabDescriptor::new(
        TabStripTabTarget::from_opaque_bytes(b"oversized-tab"),
        TabStripText::new("W".repeat(OVERSIZED_LABEL_LENGTH)),
    ));
    TabStripRetainedState::from_lease(
        TabStripProjectionLease::new(projection),
        Arc::new(PlatformFontCatalog::new(config.catalog_policy())),
        config,
    )
    .expect("tab strip retained state")
}

#[path = "composition_tests/composition_failure_propagates.rs"]
mod composition_failure_propagates;
