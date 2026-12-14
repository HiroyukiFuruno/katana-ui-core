use super::super::super::model::{
    KucDialogTarget, SearchResultMode, SearchResultRow, SelectionDialogOperation,
    SelectionDialogProjection,
};
use super::super::super::query_history::{SearchQueryArrowKeyPolicy, SearchQueryHistoryDirection};
use super::super::SelectionDialogRetainedState;
use super::{controls, search_lease};
use crate::egui::text_command_surface::TextCommandSurfaceStyle;
use crate::text_raster::{PlatformTextRasterConfig, PlatformTextRasterResources};

#[test]
fn history_policy_forwards_navigation_operations_from_the_query_input() {
    let mode_target = KucDialogTarget::from_opaque_bytes(b"history-policy-mode");
    let lease = search_lease(controls(), history_mode(mode_target.clone()))
        .query_arrow_key_policy(mode_target, SearchQueryArrowKeyPolicy::History)
        .expect("history policy");
    let resources = PlatformTextRasterResources::new(PlatformTextRasterConfig::default());
    let mut state = SelectionDialogRetainedState::new(lease, &resources);
    let style = TextCommandSurfaceStyle::standard().expect("standard style");
    let mut events = Vec::new();
    let context = egui::Context::default();
    let mut output = context.run_ui(
        egui::RawInput {
            events: vec![egui::Event::Key {
                key: egui::Key::ArrowUp,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..egui::RawInput::default()
        },
        |ui| {
            let SelectionDialogProjection::Search(mut search) = state.lease.projection.clone()
            else {
                unreachable!()
            };
            state
                .search(ui, &mut search, &style, true, &mut Vec::new(), &mut events)
                .expect("history query input");
        },
    );
    output.textures_delta.clear();
    assert!(matches!(
        events.as_slice(),
        [event]
            if matches!(
                &event.operation,
                SelectionDialogOperation::QueryHistoryNavigated {
                    mode,
                    target: Some(target),
                    value,
                    direction: SearchQueryHistoryDirection::Older,
                } if mode == &KucDialogTarget::from_opaque_bytes(b"history-policy-mode")
                    && target == &KucDialogTarget::from_opaque_bytes(b"history-policy-row")
                    && value == "previous query"
            )
    ));
}

fn history_mode(target: KucDialogTarget) -> SearchResultMode {
    SearchResultMode {
        target,
        label: "All".into(),
        query: String::new(),
        include: None,
        exclude: None,
        options: Vec::new(),
        history: vec![SearchResultRow {
            target: KucDialogTarget::from_opaque_bytes(b"history-policy-row"),
            label: "previous query".into(),
            auxiliary_label: None,
            snippet: None,
            highlights: Vec::new(),
            disabled: false,
        }],
        results: Vec::new(),
        searched: false,
    }
}
