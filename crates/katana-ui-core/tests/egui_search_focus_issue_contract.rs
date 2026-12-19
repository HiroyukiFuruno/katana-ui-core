#![cfg(feature = "egui")]

use katana_ui_core::atom::TextArea;

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceHostRootFrame,
    EguiTextCommandSurfacePresentation, EguiTextCommandSurfaceRootEventTransport,
    EguiTextCommandSurfaceRootFactory, EguiTextCommandSurfaceSearchPresentation,
    KucInteractionActionClass, KucInteractionSelector, KucOrderedHistoryPort,
    KucOrderedHistoryPortError, KucOrderedHistoryRequest, KucOrderedHistoryResponse,
    KucRootEventBatchContext, KucRootEventBatchForwarder, TextCommandSurfaceStyle,
};

use katana_ui_core::molecule::command_chrome::{
    CommandChromeSearchEvent, CommandChromeSearchPresentation, CommandChromeText,
    SearchControlIcons, SearchControlStrings, SearchResultSummaryTemplate,
};

use katana_ui_core::molecule::structured::{
    ReplaceMode, SearchControlStripEvent, SearchNavigationDirection, SearchOptions,
};

use katana_ui_core::render_model::UiStateId;

use katana_ui_core::text_surface::{
    TextSurface, TextSurfaceEvent, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

#[derive(Default)]
struct SearchOwner {
    query: String,
    active: usize,
    navigations: usize,
    document_changes: usize,
    replace_changes: usize,
}

struct Forwarder;

struct HistoryProbe(Rc<Cell<usize>>);

#[test]
fn full_root_empty_zero_and_invalid_queries_preserve_host_state() {
    for (query, result_count, active_index) in [
        ("", Some(0), None),
        ("no-match", Some(0), None),
        ("[invalid", None, None),
    ] {
        let context = egui::Context::default();
        context.enable_accesskit();
        let owner = Rc::new(RefCell::new(SearchOwner {
            query: query.to_owned(),
            ..Default::default()
        }));
        let mut root = EguiTextCommandSurfaceRootFactory::new()
            .retain_with_lease(lease(1, Rc::clone(&owner)))
            .expect("root");
        let (initial, _) = frame(&context, &mut root, Vec::new());
        let mut click = initial
            .interaction_locator()
            .begin_click(KucInteractionSelector::new(
                "search-fixture:query",
                KucInteractionActionClass::TextInput,
            ))
            .expect("query click");
        for _ in 0..3 {
            let mut input = egui::RawInput::default();
            click
                .apply_to_raw_input_once(&mut input)
                .expect("apply click");
            let (current, _) = frame(&context, &mut root, input.events);
            if let Some(next) = click
                .advance(current.interaction_locator())
                .expect("advance")
            {
                click = next;
            } else {
                break;
            }
        }
        let (_, output) = frame(&context, &mut root, Vec::new());
        assert_query_focus(&output);
        root.synchronize_with_lease(lease_with_results(
            2,
            Rc::clone(&owner),
            result_count,
            active_index,
        ))
        .expect("empty-result projection");
        frame(&context, &mut root, Vec::new());
        let before = owner.borrow().active;
        frame(&context, &mut root, key(egui::Key::ArrowUp, false));
        {
            let state = owner.borrow();
            assert_eq!(state.active, before);
            assert_eq!(state.query, query);
            assert_eq!(state.document_changes, 0);
        }
        frame(&context, &mut root, key(egui::Key::ArrowDown, false));
        let state = owner.borrow();
        assert_eq!(state.active, before);
        assert_eq!(state.query, query);
        assert_eq!(state.navigations, 2);
        assert_eq!(state.document_changes, 0);
    }
}

#[path = "egui_search_focus_issue_contract/navigation.rs"]
mod navigation;
use navigation::lease_with_navigation_scope;

#[path = "egui_search_focus_issue_contract/accesskit_input_text.rs"]
mod accesskit_input_text;
use accesskit_input_text::focus_text_input;

#[path = "egui_search_focus_issue_contract/focus_lease_results.rs"]
mod focus_lease_results;
use focus_lease_results::{
    assert_query_focus, assert_text_input_focus, focus_document, frame, key, lease,
    lease_with_results,
};
