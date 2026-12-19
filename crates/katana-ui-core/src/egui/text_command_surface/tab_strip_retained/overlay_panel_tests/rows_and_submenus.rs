use super::*;

const ROW_CENTER_FACTOR: f32 = 0.5;

const SUBMENU_ATTEMPT_COUNT: usize = 3;

fn submenu_attempts(cursor: egui::Pos2) -> [Vec<egui::Event>; SUBMENU_ATTEMPT_COUNT] {
    let click = |pressed| egui::Event::PointerButton {
        pos: cursor,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    [
        vec![egui::Event::PointerMoved(cursor)],
        vec![egui::Event::PointerMoved(cursor), click(true), click(false)],
        vec![click(true), click(false)],
    ]
}

#[test]
fn overlay_panel_activates_submenu_parent_without_forwarding_a_host_operation() {
    let mut state = build_state();
    let entries = localized_submenu_entries();
    let context = egui::Context::default();
    let (panel, _) = render_panel_frame(
        &context,
        &mut state,
        &entries,
        Vec::new(),
        None,
        "submenu-activation",
    )
    .expect("initial submenu parent should render");
    let pointer = egui::pos2(
        panel.bounds.min.x + OVERLAY_PADDING_PX + 12.0,
        panel.bounds.min.y + OVERLAY_PADDING_PX + OVERLAY_ROW_HEIGHT_PX / 2.0,
    );

    let _ = render_panel_frame(
        &context,
        &mut state,
        &entries,
        Vec::new(),
        None,
        "submenu-activation",
    )
    .expect("submenu panel layout should settle before pointer input");
    let _ = render_panel_frame(
        &context,
        &mut state,
        &entries,
        Vec::new(),
        None,
        "submenu-activation",
    )
    .expect("submenu panel layer should register before pointer input");
    assert_foreground_pointer(&context, pointer);

    let (panel, _) = render_panel_frame(
        &context,
        &mut state,
        &entries,
        submenu_activation_events(pointer),
        None,
        "submenu-activation",
    )
    .expect("submenu parent activation should render");
    assert_eq!(panel.open_submenu, Some(0));
    assert!(!panel.closed);
}

fn submenu_activation_events(pointer: egui::Pos2) -> Vec<egui::Event> {
    let click = |pressed| egui::Event::PointerButton {
        pos: pointer,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    vec![
        egui::Event::PointerMoved(pointer),
        click(true),
        click(false),
    ]
}

fn assert_foreground_pointer(context: &egui::Context, pointer: egui::Pos2) {
    assert!(
        context
            .layer_id_at(pointer)
            .is_some_and(|layer| layer.order == egui::Order::Foreground)
    );
}

#[path = "rows_and_submenus/submenu_overlay_panel.rs"]
mod submenu_overlay_panel;
use submenu_overlay_panel::localized_submenu_entries;
