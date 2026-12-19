const REPROJECTED_REVISION: u64 = 3;

use super::*;

#[path = "support/accesskit.rs"]
mod accesskit;

pub(super) use accesskit::AccessKit;

pub(super) fn assert_query_typing(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
) -> egui::FullOutput {
    let (_, typed_frame) = render(
        context,
        root,
        vec![egui::Event::Ime(egui::ImeEvent::Commit(
            "needle".to_owned(),
        ))],
    );
    assert_eq!(
        typed_frame
            .search_record
            .as_ref()
            .expect("search record")
            .query
            .hit_target,
        "search-focus-contract:query"
    );
    let (typed_output, _) = render(context, root, Vec::new());
    AccessKit::assert_text_input(&typed_output, QUERY_LABEL, "needle");
    AccessKit::assert_text_input(&typed_output, DOCUMENT_LABEL, DOCUMENT_VALUE);

    typed_output
}

pub(super) fn focus_document(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    typed_output: &egui::FullOutput,
) {
    let document = AccessKit::bounds(typed_output, DOCUMENT_LABEL);
    let _ = render(context, root, vec![pointer_button(document.center(), true)]);
    let _ = render(
        context,
        root,
        vec![pointer_button(document.center(), false)],
    );
    let (_, document_focused) = render(context, root, Vec::new());
    assert!(
        document_focused
            .search_record
            .as_ref()
            .expect("search record")
            .focused_target
            .is_none(),
        "the user can move focus away from the query"
    );
}

pub(super) fn assert_reprojected_focus(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    focused: EguiTextCommandSurfacePresentation,
    style: TextCommandSurfaceStyle,
    target: &[u8],
) {
    root.synchronize(
        EguiTextCommandSurfaceHostProjectionEncoder::token(
            REPROJECTED_REVISION,
            target,
            focused,
            style,
        )
        .expect("reprojected focus token"),
    )
    .expect("same request synchronizes");
    let (reprojected_output, reprojected_frame) = render(context, root, Vec::new());
    assert!(
        reprojected_frame
            .search_record
            .as_ref()
            .expect("search record")
            .focused_target
            .is_none(),
        "reprojecting an issued request must not interrupt user focus"
    );
    assert_ne!(
        AccessKit::focus(&reprojected_output),
        AccessKit::node_id(&reprojected_output, QUERY_LABEL),
        "the AccessKit focus node must remain with the user-selected target"
    );
}

#[path = "support/search_presentation_focus.rs"]
mod search_presentation_focus;
pub(super) use search_presentation_focus::{
    focus_query, pointer_button, render, search_presentation,
};
