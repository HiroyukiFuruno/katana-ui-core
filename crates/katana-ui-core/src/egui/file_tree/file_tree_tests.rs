use super::*;

#[test]
fn stale_row_projection_closes_the_menu_without_delivery() {
    let context = egui::Context::default();
    let mut adapter = EguiFileTreeAdapter::new("stale-file-tree").expect("adapter");
    let options = options();
    let _ = show(
        &context,
        &mut adapter,
        input(pointer_button(
            egui::pos2(12.0, 8.0),
            egui::PointerButton::Secondary,
            true,
        )),
        &options,
    );
    let _ = show(
        &context,
        &mut adapter,
        input(pointer_button(
            egui::pos2(12.0, 8.0),
            egui::PointerButton::Secondary,
            false,
        )),
        &options,
    );
    let replacement = EguiFileTreeOptions::new(vec![FileTreeItem::new("one", "replaced.md")])
        .context_menu_items(vec![ContextMenuPresentationItem::action(
            "inspect", "Inspect",
        )]);
    let output = show(
        &context,
        &mut adapter,
        input(pointer_button(
            egui::pos2(20.0, 25.0),
            egui::PointerButton::Primary,
            true,
        )),
        &replacement,
    );
    assert!(output.events.is_empty());
}

#[test]
fn keyboard_open_escape_and_disabled_items_do_not_emit_a_selection() {
    let context = egui::Context::default();
    let mut adapter = EguiFileTreeAdapter::new("keyboard-file-tree").expect("adapter");
    let disabled = EguiFileTreeOptions::new(vec![FileTreeItem::new("one", "one.md")])
        .context_menu_items(vec![ContextMenuPresentationItem {
            enabled: false,
            ..ContextMenuPresentationItem::action("disabled", "Disabled")
        }]);
    open_disabled_menu(&context, &mut adapter, &disabled);
    assert_no_disabled_selection(&context, &mut adapter, &disabled);
}

fn open_disabled_menu(
    context: &egui::Context,
    adapter: &mut EguiFileTreeAdapter,
    disabled: &EguiFileTreeOptions,
) {
    let _ = show(
        context,
        adapter,
        input(pointer_button(
            egui::pos2(POINTER_X, POINTER_Y),
            egui::PointerButton::Primary,
            true,
        )),
        disabled,
    );
    let _ = show(
        context,
        adapter,
        input(pointer_button(
            egui::pos2(POINTER_X, POINTER_Y),
            egui::PointerButton::Primary,
            false,
        )),
        disabled,
    );
    let opened = show(
        context,
        adapter,
        input(vec![egui::Event::Key {
            key: egui::Key::F10,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::SHIFT,
        }]),
        disabled,
    );
    assert!(opened.events.is_empty());
}

#[path = "tests/input_menu_selection.rs"]
mod input_menu_selection;
use input_menu_selection::{assert_no_disabled_selection, input, options, pointer_button, show};

const POINTER_X: f32 = 12.0;
const POINTER_Y: f32 = 8.0;
