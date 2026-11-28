use super::CloseableTabStripAdapter;
use crate::molecule::structured::{CloseableTab, CloseableTabClosePresentation, CloseableTabStrip};

const SCREEN_SIZE: egui::Vec2 = egui::vec2(600.0, 100.0);

fn frame(
    context: &egui::Context,
    strip: &mut CloseableTabStrip,
    enabled: bool,
    events: Vec<egui::Event>,
) -> (egui::FullOutput, usize) {
    let mut count = 0;
    let mut output = context.run_ui(
        egui::RawInput {
            events,
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN_SIZE)),
            ..Default::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.add_enabled_ui(enabled, |ui| {
                    count = CloseableTabStripAdapter.show(ui, strip).events().len();
                });
            });
        },
    );
    output.textures_delta.clear();
    (output, count)
}

#[test]
fn parent_disabled_close_button_rejects_accesskit_action() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut strip =
        CloseableTabStrip::new("Tabs").tab(CloseableTab::new("one", "One").close_presentation(
            CloseableTabClosePresentation::new("×", "Close One", "Close One"),
        ));
    let (initial, _) = frame(&context, &mut strip, true, vec![]);
    let node = initial
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update
                .nodes
                .iter()
                .find_map(|(id, node)| (node.label() == Some("Close One")).then_some(*id))
        })
        .expect("close button AX node");
    let click = || {
        vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Click,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: node,
                data: None,
            },
        )]
    };
    let (disabled, events) = frame(&context, &mut strip, false, click());
    assert_eq!(events, 0);
    assert!(
        disabled
            .platform_output
            .accesskit_update
            .as_ref()
            .is_some_and(|update| {
                update
                    .nodes
                    .iter()
                    .any(|(id, value)| *id == node && value.is_disabled())
            })
    );
    assert_eq!(frame(&context, &mut strip, true, click()).1, 1);
    assert_eq!(frame(&context, &mut strip, true, vec![]).1, 0);
}
