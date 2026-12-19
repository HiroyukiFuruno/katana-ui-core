use super::root_frame_support::*;

use super::search_support::*;

use super::search_support_tail::*;

use super::support::*;

use super::*;

pub(super) fn focus_search(
    context: &egui::Context,
    root: &mut super::SanitizedDocumentRoot,
    label: &str,
) -> egui::Rect {
    let output = run_search_root_frame(context, root, Vec::new()).0;
    let bounds = accesskit_bounds(&output, egui::accesskit::Role::TextInput, label);
    for pressed in [true, false] {
        let frame = run_search_root_frame(
            context,
            root,
            vec![pointer_button(bounds.center(), pressed)],
        )
        .1;
        assert_eq!(frame.output.events().event_cardinality(), 0);
    }
    bounds
}

#[test]
fn missing_tab_event_batch_fails_closed_without_calling_forwarder() {
    let mut root = SanitizedDocumentRootFactory::new()
        .retain(input(1, b"document", "本文"))
        .expect("retain succeeds");
    let frame = run_root_frame_events(&egui::Context::default(), &mut root, Vec::new()).1;
    let _ = frame.tab_closed_events.borrow_mut().take();
    let mut forwarder = RecordingForwarder {
        calls: 0,
        transport_debug: None,
        reject_forwarding: false,
    };

    assert_eq!(
        frame.forward_events_once(&mut forwarder),
        Err(SanitizedDocumentRootEventForwardError::InconsistentTabEventBatch)
    );
    assert_eq!(forwarder.calls, 0);
}

#[test]
fn consumed_child_event_channels_fail_closed_through_real_root_forwarding() {
    for channel in ["search", "command", "context menu"] {
        let mut root = SanitizedDocumentRootFactory::new()
            .retain(input(1, b"event-channel", "本文 ⭐️"))
            .expect("retain succeeds");
        let context = egui::Context::default();
        let frame = run_root_frame_events(&context, &mut root, Vec::new()).1;
        match channel {
            "search" => {
                let _ = frame.search_events.borrow_mut().take();
            }
            "command" => {
                let _ = frame.command_events.borrow_mut().take();
            }
            "context menu" => {
                let _ = frame.context_menu_events.borrow_mut().take();
            }
            _ => unreachable!(),
        }
        let mut forwarder = RecordingForwarder {
            calls: 0,
            transport_debug: None,
            reject_forwarding: false,
        };

        let result = frame.forward_events_once(&mut forwarder);
        assert!(
            matches!(
                (channel, result),
                (
                    "search",
                    Err(SanitizedDocumentRootEventForwardError::InconsistentSearchEventBatch)
                ) | (
                    "command",
                    Err(SanitizedDocumentRootEventForwardError::InconsistentCommandEventBatch)
                ) | (
                    "context menu",
                    Err(SanitizedDocumentRootEventForwardError::InconsistentContextMenuEventBatch)
                )
            ),
            "{channel} channel must fail through its typed consistency error"
        );
        assert_eq!(forwarder.calls, 0);
    }
}

fn rejecting_search_input(
    context: &egui::Context,
    root: &mut super::SanitizedDocumentRoot,
    initial_output: &egui::FullOutput,
    operation: &str,
) -> Vec<egui::Event> {
    if operation == "option" {
        let node = accesskit_button(initial_output, "大文字小文字 ⭐️").0;
        vec![accesskit_click(node)]
    } else {
        let (label, text) = if operation == "query" {
            ("検索語 ⭐️", "日本語 ⭐️👩‍💻")
        } else {
            ("置換 ⭐️", "置換後 ⭐️👩‍💻")
        };
        focus_search(context, root, label);
        vec![egui::Event::Ime(egui::ImeEvent::Commit(text.to_string()))]
    }
}

fn rejecting_search_root(
    text_calls: &Rc<RefCell<usize>>,
    unit_calls: &Rc<RefCell<usize>>,
) -> super::SanitizedDocumentRoot {
    SanitizedDocumentRootFactory::new()
        .retain(input_with_rejecting_recorders(
            1,
            text_calls.clone(),
            unit_calls.clone(),
        ))
        .expect("retain succeeds")
}

fn assert_only_one_search_event(frame: &super::SanitizedDocumentRootFrame) {
    assert_eq!(
        (
            frame.output.events().event_cardinality(),
            frame.search_events.borrow().as_ref().map_or(0, Vec::len)
        ),
        (0, 1)
    );
}

#[path = "root_event_channels/assert_tab_debug.rs"]
mod assert_tab_debug;
pub(super) use assert_tab_debug::{
    assert_debug_omits, recording_forwarder, verify_public_tab_forwarding,
    verify_rejecting_search_callbacks,
};
