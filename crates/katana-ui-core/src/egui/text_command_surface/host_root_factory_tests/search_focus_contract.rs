const TEST_VIEWPORT_SIZE: egui::Vec2 = egui::vec2(1280.0, 720.0);

use super::*;
use crate::egui::text_command_surface::EguiTextCommandSurfaceSearchPresentation;
use crate::molecule::command_chrome::{
    CommandChromeCapability, CommandChromeSearchPresentation, CommandChromeText,
    SearchControlCapabilities, SearchControlIcons, SearchControlStrings,
    SearchResultSummaryTemplate,
};
use crate::molecule::structured::{ReplaceMode, SearchOptions};
use crate::render_model::UiStateId;
use crate::text_surface::{TextSurfaceFocusRequest, TextSurfaceFocusRequestToken};

#[path = "search_focus_contract/support.rs"]
mod support;
use support::*;

const QUERY_LABEL: &str = "Search query";
const DOCUMENT_LABEL: &str = "Document";
const DOCUMENT_VALUE: &str = "opaque text";

#[test]
fn public_root_query_focus_request_is_one_shot_and_accesskit_targets_the_query() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let style = TextCommandSurfaceStyle::standard().expect("standard style");
    let target = b"search-focus-contract";
    let mut initial = presentation();
    initial.text.accessibility_label = DOCUMENT_LABEL.to_owned();
    initial.search = Some(search_presentation(None));
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain(
            EguiTextCommandSurfaceHostProjectionEncoder::token(
                1,
                target,
                initial.clone(),
                style.clone(),
            )
            .expect("initial token"),
        )
        .expect("retain root");

    let (initial_output, initial_frame) = render(&context, &mut root, Vec::new());
    assert!(
        initial_frame
            .search_record
            .as_ref()
            .expect("search record")
            .focused_target
            .is_none(),
        "merely displaying the search strip must not steal document focus"
    );
    AccessKit::assert_text_input(&initial_output, QUERY_LABEL, "");

    let focused = focus_query(&context, &mut root, &initial, &style, target);
    let typed_output = assert_query_typing(&context, &mut root);
    focus_document(&context, &mut root, &typed_output);
    assert_reprojected_focus(&context, &mut root, focused, style, target);
}
