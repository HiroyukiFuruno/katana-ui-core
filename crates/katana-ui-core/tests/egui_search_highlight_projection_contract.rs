#![cfg(feature = "egui")]

use katana_ui_core::atom::TextArea;

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostRoot,
    EguiTextCommandSurfaceHostRootFrame, EguiTextCommandSurfacePresentation,
    EguiTextCommandSurfaceRootEventTransport, EguiTextCommandSurfaceRootFactory, KucDialogControls,
    KucDialogTarget, KucRootEventBatchDispatcher, KucRootEventBatchForwarder,
    SearchHighlightProjection, SearchHighlightProjectionError, SearchResultMode,
    SearchResultProjection, SearchResultRow, SelectionDialogEvent, SelectionDialogOperation,
    SelectionDialogProjection, SelectionDialogProjectionError, SelectionDialogProjectionLease,
    TextCommandSurfaceStyle,
};

use katana_ui_core::molecule::command_chrome::{
    CommandChromeSearchEvent, CommandChromeToolbarEvent, FloatingCommandToolbarEvent,
};

use katana_ui_core::molecule::selection::ContextMenuEvent;

use katana_ui_core::render_model::UiStateId;

use katana_ui_core::text_surface::{
    TextSurface, TextSurfaceEvent, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

#[derive(Default)]
struct Host {
    operations: Vec<SelectionDialogOperation>,
    text_changes: Vec<String>,
}

#[test]
fn invalid_ranges_are_typed_and_validation_precedence_is_stable() {
    let error = SearchHighlightProjection::new("⭐️", &[(0, 1)]).unwrap_err();
    assert!(error.to_string().contains("InvalidUtf8Boundary"));
    let as_error: &dyn std::error::Error = &error;
    assert!(as_error.source().is_none());
    assert!(matches!(
        SearchHighlightProjection::new("⭐️", &[(7, 2)]),
        Err(SearchHighlightProjectionError::Reversed {
            index: 0,
            start: 7,
            end: 2
        })
    ));
    assert!(matches!(
        SearchHighlightProjection::new("⭐️", &[(1, 7)]),
        Err(SearchHighlightProjectionError::OutOfBounds { index: 0, .. })
    ));
    assert!(matches!(
        SearchHighlightProjection::new("⭐️", &[(0, 1)]),
        Err(SearchHighlightProjectionError::InvalidUtf8Boundary { index: 0, .. })
    ));
    assert!(matches!(
        SearchHighlightProjection::new("⭐️", &[(0, 0), (1, 1)]),
        Err(SearchHighlightProjectionError::InvalidUtf8Boundary { index: 1, .. })
    ));
}

#[path = "egui_search_highlight_projection_contract/root_input_drives_projection.rs"]
mod root_input_drives_projection;

#[path = "egui_search_highlight_projection_contract/host.rs"]
mod host;
use host::{controls, frame, root, target};
