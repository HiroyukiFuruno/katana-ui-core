use super::discard_delivery_contract::RecordingForwarder;
use super::navigation_contract::frame;
use super::*;
use crate::text_surface::{
    TextSurfaceEvent, TextSurfaceFocusRequest, TextSurfaceFocusRequestToken,
};

const BODY: &str = "one\nmiddle line\nthree";
const DOCUMENT: &str = "Control navigation document";
const INITIAL_CARET: usize = 8;

fn fixture() -> (
    egui::Context,
    EguiTextCommandSurfaceHostRoot,
    egui::FullOutput,
) {
    let ctx = egui::Context::default();
    let mut value = presentation();
    value.text.value = BODY.into();
    value.text.accessibility_label = DOCUMENT.into();
    value.text.selection_start = INITIAL_CARET;
    value.text.selection_end = INITIAL_CARET;
    value.text.focus_request = Some(TextSurfaceFocusRequest::new(
        TextSurfaceFocusRequestToken::new("control-navigation-focus"),
        true,
    ));
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        1,
        b"control-navigation-root",
        value,
        TextCommandSurfaceStyle::standard().expect("style"),
    )
    .expect("token");
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain(token)
        .expect("root");
    frame(&ctx, &mut root, vec![]);
    let (_, full) = frame(&ctx, &mut root, vec![]);
    (ctx, root, full)
}

#[test]
fn control_navigation_has_platform_semantics_without_mutating_document_or_history() {
    for (key, mac_caret) in [
        (egui::Key::A, 4),
        (egui::Key::E, 15),
        (egui::Key::P, 3),
        /* WHY: この固定フォントでは同じ横位置が最終行の4文字目に当たる。 */
        (egui::Key::N, 20),
        (egui::Key::B, 7),
        (egui::Key::F, 9),
    ] {
        let (ctx, mut root, initial) = fixture();
        let (moved, full) = frame(&ctx, &mut root, physical_key(key, egui::Modifiers::CTRL));
        let mut forwarder = RecordingForwarder::default();
        moved
            .forward_events_once(&mut forwarder)
            .expect("deliver navigation");
        if cfg!(target_os = "macos") {
            assert_eq!(
                selections(&forwarder.text_events),
                [(mac_caret, mac_caret)],
                "{key:?}"
            );
            assert_eq!(forwarder.text_events.len(), 1);
            assert_matches_plain_navigation(key, &forwarder.text_events);
            assert_ne!(ax_selection(&initial), ax_selection(&full));
        } else {
            assert!(forwarder.text_events.is_empty());
            assert_eq!(ax_selection(&initial), ax_selection(&full));
        }
        assert_unchanged_document(&root, &full);
        let (redraw, _) = frame(&ctx, &mut root, vec![]);
        let count = forwarder.text_events.len();
        redraw.forward_events_once(&mut forwarder).expect("redraw");
        assert_eq!(forwarder.text_events.len(), count);
    }
}

#[test]
fn logical_command_a_keeps_select_all_on_every_platform() {
    let (ctx, mut root, _) = fixture();
    let (selected, full) = frame(
        &ctx,
        &mut root,
        physical_key(egui::Key::A, egui::Modifiers::COMMAND),
    );
    let mut forwarder = RecordingForwarder::default();
    selected
        .forward_events_once(&mut forwarder)
        .expect("select all");
    assert_eq!(selections(&forwarder.text_events), [(0, BODY.len())]);
    assert_eq!(forwarder.text_events.len(), 1);
    assert_unchanged_document(&root, &full);
}

fn physical_key(key: egui::Key, modifiers: egui::Modifiers) -> Vec<egui::Event> {
    let mut events = vec![egui::Event::ModifiersChanged(modifiers)];
    events.extend([true, false].map(|pressed| egui::Event::Key {
        key,
        physical_key: Some(key),
        pressed,
        repeat: false,
        modifiers,
    }));
    events
}

fn selections(events: &[TextSurfaceEvent]) -> Vec<(usize, usize)> {
    events
        .iter()
        .filter_map(|event| match event {
            TextSurfaceEvent::SelectionChanged {
                selection_start,
                selection_end,
            } => Some((*selection_start, *selection_end)),
            _ => None,
        })
        .collect()
}

fn ax_selection(full: &egui::FullOutput) -> String {
    let tree = full
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("AX tree");
    let (_, document) = tree
        .nodes
        .iter()
        .find(|(_, node)| node.label() == Some(DOCUMENT))
        .expect("document");
    assert!(document.text_selection().is_some());
    format!("{:?}", document.text_selection())
}

fn assert_unchanged_document(root: &EguiTextCommandSurfaceHostRoot, full: &egui::FullOutput) {
    let tree = full
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("AX tree");
    assert!(
        tree.nodes
            .iter()
            .any(|(_, node)| node.label() == Some(DOCUMENT) && node.value() == Some(BODY))
    );
    assert_eq!(
        root.ui_selection_before_input().availability(),
        crate::egui::text_command_surface::KucUiSelectionAvailability::FocusedEditable
    );
}

fn assert_matches_plain_navigation(key: egui::Key, control_events: &[TextSurfaceEvent]) {
    let mapped = match key {
        egui::Key::A => egui::Key::Home,
        egui::Key::E => egui::Key::End,
        egui::Key::P => egui::Key::ArrowUp,
        egui::Key::N => egui::Key::ArrowDown,
        egui::Key::B => egui::Key::ArrowLeft,
        egui::Key::F => egui::Key::ArrowRight,
        _ => unreachable!("navigation fixture key"),
    };
    let (ctx, mut root, _) = fixture();
    let (moved, _) = frame(&ctx, &mut root, physical_key(mapped, egui::Modifiers::NONE));
    let mut plain = RecordingForwarder::default();
    moved
        .forward_events_once(&mut plain)
        .expect("plain navigation");
    assert_eq!(selections(control_events), selections(&plain.text_events));
}
