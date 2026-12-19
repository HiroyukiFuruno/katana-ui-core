use super::*;

#[test]
fn global_menu_and_tab_context_menu_do_not_share_pointer_input() {
    use katana_ui_core::egui::text_command_surface::{
        TabStripContextMenuPresentation, TabStripCorrelation, TabStripMenuEntry,
        TabStripMenuOperation, TabStripProjection, TabStripProjectionLease,
        TabStripTabCapabilities, TabStripTabDescriptor, TabStripTabTarget, TabStripText,
    };
    let tab = TabStripTabDescriptor::new(
        TabStripTabTarget::from_opaque_bytes(b"other-popup-tab"),
        TabStripText::new("Other popup tab"),
    )
    .capabilities(
        TabStripTabCapabilities::new()
            .selectable(true)
            .closeable(true),
    )
    .context_menu(
        TabStripContextMenuPresentation::new().entry(TabStripMenuEntry::action(
            TabStripText::new("Other popup close"),
            TabStripText::new("Other popup close"),
            TabStripMenuOperation::RequestClose,
        )),
    );
    let tabs = TabStripProjection::new(
        1,
        TabStripCorrelation::from_opaque_bytes(b"other-popup-correlation"),
    )
    .tab(tab);
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(
            lease(1, false, true, Rc::new(RefCell::new(Vec::new())))
                .with_tab_strip(TabStripProjectionLease::new(tabs)),
        )
        .expect("root");
    let context = egui::Context::default();
    context.enable_accesskit();
    let (_, initial) = frame(&context, &mut root, Vec::new());
    let (_, tab_bounds) = button(&initial, "Other popup tab").expect("tab bounds");
    let (_, menu_bounds) = button(&initial, "Global actions").expect("global bounds");
    let tab_point = tab_bounds.center();
    let (_, tab_open) = frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(tab_point),
            egui::Event::PointerButton {
                pos: tab_point,
                button: egui::PointerButton::Secondary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos: tab_point,
                button: egui::PointerButton::Secondary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    assert!(
        button(&tab_open, "Other popup close").is_some(),
        "real tab menu must open first"
    );
    let global_point = menu_bounds.center();
    let (_, global_open) = frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(global_point),
            egui::Event::PointerButton {
                pos: global_point,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos: global_point,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    assert!(
        button(&global_open, "Global action").is_some(),
        "global menu must open"
    );
    let (_, after_global) = frame(&context, &mut root, Vec::new());
    assert!(
        button(&after_global, "Other popup close").is_none(),
        "global trigger dismisses the old popup"
    );
    let (_, after_tab_click) = frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(tab_point),
            egui::Event::PointerButton {
                pos: tab_point,
                button: egui::PointerButton::Secondary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos: tab_point,
                button: egui::PointerButton::Secondary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    assert!(
        button(&after_tab_click, "Other popup close").is_none(),
        "open global menu owns this outside click"
    );
    let (_, settled) = frame(&context, &mut root, Vec::new());
    assert!(
        button(&settled, "Other popup close").is_none(),
        "the same click cannot reopen the tab menu"
    );
}
