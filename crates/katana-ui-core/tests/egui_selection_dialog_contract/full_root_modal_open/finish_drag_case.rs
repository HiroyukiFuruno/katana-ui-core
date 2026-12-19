use super::*;

pub(super) fn finish_drag_case(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    host: &mut Host,
    tab_host: &Arc<Mutex<modal_tab_host::HostState>>,
    tab_a: &katana_ui_core::egui::text_command_surface::TabStripTabTarget,
    tab_b: &katana_ui_core::egui::text_command_surface::TabStripTabTarget,
) {
    let after_click = frame(context, root, Vec::new(), host).1;
    let source = modal_tab_host::button_bounds(&after_click, "ドラッグタブ");
    let destination = modal_tab_host::button_bounds(&after_click, "移動先");
    frame(
        context,
        root,
        vec![
            egui::Event::PointerMoved(source.center()),
            egui::Event::PointerButton {
                pos: source.center(),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ],
        host,
    );
    frame(
        context,
        root,
        vec![egui::Event::PointerMoved(egui::pos2(
            source.center().x + 10.0,
            source.center().y,
        ))],
        host,
    );
    let drop = egui::pos2(destination.max.x - 1.0, destination.center().y);
    frame(context, root, vec![egui::Event::PointerMoved(drop)], host);
    frame(
        context,
        root,
        vec![egui::Event::PointerButton {
            pos: drop,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
        host,
    );
    let tab_state = tab_host.lock().unwrap();
    assert!(tab_state.active_drag.is_none());
    assert_eq!(tab_state.tab_order, vec![tab_b.clone(), tab_a.clone()]);
}
