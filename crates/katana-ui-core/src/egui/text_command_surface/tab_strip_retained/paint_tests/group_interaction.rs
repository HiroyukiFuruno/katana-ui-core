use super::*;
use crate::egui::text_command_surface::TabStripGroupPopupPresentation;

const GROUP_INTERACTION_VIEWPORT: egui::Vec2 = egui::vec2(200.0, 40.0);

#[test]
fn render_group_starts_drag_from_real_primary_pointer_motion() {
    let group = TabStripGroupDescriptor::new(
        TabStripGroupTarget::from_opaque_bytes(b"drag-group"),
        TabStripText::new("Drag group"),
    )
    .capabilities(TabStripGroupCapabilities::new().draggable(true));
    let mut state = build_state();
    let context = egui::Context::default();
    let pointer = egui::pos2(12.0, 12.0);

    for events in [
        vec![egui::Event::PointerMoved(pointer)],
        vec![
            egui::Event::PointerMoved(pointer),
            egui::Event::PointerButton {
                pos: pointer,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ],
        vec![egui::Event::PointerMoved(egui::pos2(48.0, 12.0))],
    ] {
        render_group_frame(&context, &mut state, &group, events);
    }

    assert_eq!(
        state.group_drag.as_ref().map(|drag| &drag.source),
        Some(&TabStripGroupTarget::from_opaque_bytes(b"drag-group"))
    );
}

#[test]
fn secondary_click_opens_nonrenamable_group_popup_without_a_rename_draft() {
    let group = TabStripGroupDescriptor::new(
        TabStripGroupTarget::from_opaque_bytes(b"nonrenamable-popup"),
        TabStripText::new("Popup group"),
    )
    .capabilities(TabStripGroupCapabilities::new().menu_available(true))
    .popup(TabStripGroupPopupPresentation::new().rename_placeholder(TabStripText::new("Name")));
    let mut state = build_state();
    let context = egui::Context::default();
    let pointer = egui::pos2(12.0, 12.0);

    for events in [
        vec![egui::Event::PointerMoved(pointer)],
        vec![egui::Event::PointerButton {
            pos: pointer,
            button: egui::PointerButton::Secondary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        }],
        vec![egui::Event::PointerButton {
            pos: pointer,
            button: egui::PointerButton::Secondary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
    ] {
        render_group_frame(&context, &mut state, &group, events);
    }

    assert!(matches!(
        state.overlay,
        TabStripOverlayState::GroupPopup { rename: None, .. }
    ));
}

fn render_group_frame(
    context: &egui::Context,
    state: &mut TabStripRetainedState,
    group: &TabStripGroupDescriptor,
    events: Vec<egui::Event>,
) {
    let mut x = 0.0;
    let mut operations = Vec::new();
    let mut active_reveal_pending = false;
    let mut output = context.run_ui(
        egui::RawInput {
            events,
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                GROUP_INTERACTION_VIEWPORT,
            )),
            ..Default::default()
        },
        |ui| {
            state
                .render_group(
                    ui,
                    group,
                    "root-group-0".to_owned(),
                    &mut x,
                    ui.available_rect_before_wrap(),
                    &mut operations,
                    &mut active_reveal_pending,
                )
                .expect("group interaction frame should render");
        },
    );
    output.textures_delta.clear();
}
