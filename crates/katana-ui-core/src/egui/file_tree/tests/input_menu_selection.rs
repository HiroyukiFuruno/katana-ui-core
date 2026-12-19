use super::*;

pub(super) fn options() -> EguiFileTreeOptions {
    EguiFileTreeOptions::new(vec![
        FileTreeItem::new("one", "one.md"),
        FileTreeItem::new("two", "two.md"),
    ])
    .context_menu_items(vec![ContextMenuPresentationItem::action(
        "inspect", "Inspect",
    )])
}

pub(super) fn input(events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(360.0, 240.0),
        )),
        events,
        ..egui::RawInput::default()
    }
}

pub(super) fn pointer_button(
    pos: egui::Pos2,
    button: egui::PointerButton,
    pressed: bool,
) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(pos),
        egui::Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

pub(super) fn show(
    context: &egui::Context,
    adapter: &mut EguiFileTreeAdapter,
    input: egui::RawInput,
    options: &EguiFileTreeOptions,
) -> EguiFileTreeOutput {
    let mut captured = None;
    let mut platform = context.run_ui(input, |ui| {
        captured = Some(adapter.show(ui, options).expect("file tree frame"));
    });
    platform.textures_delta.clear();
    captured.expect("output")
}

#[test]
fn public_raw_input_context_menu_delivers_the_opened_row_once() {
    let context = egui::Context::default();
    let mut adapter = EguiFileTreeAdapter::new("public-file-tree").expect("adapter");
    let options = options();
    let selected = select_second_menu_item(&context, &mut adapter, &options);
    assert_eq!(selected, expected_selection());
    assert!(
        show(&context, &mut adapter, input(Vec::new()), &options)
            .events
            .is_empty()
    );
}

pub(super) fn select_second_menu_item(
    context: &egui::Context,
    adapter: &mut EguiFileTreeAdapter,
    options: &EguiFileTreeOptions,
) -> Vec<EguiFileTreeEvent> {
    let _ = show(
        context,
        adapter,
        input(pointer_button(
            egui::pos2(12.0, 30.0),
            egui::PointerButton::Secondary,
            true,
        )),
        options,
    );
    let opened = show(
        context,
        adapter,
        input(pointer_button(
            egui::pos2(12.0, 30.0),
            egui::PointerButton::Secondary,
            false,
        )),
        options,
    );
    assert!(opened.events.is_empty());
    let menu_bounds = adapter.menu.last_successful_bounds().expect("menu bounds");
    let menu_item = egui::pos2(menu_bounds.x as f32 + 10.0, menu_bounds.y as f32 + 15.0);

    let _ = show(
        context,
        adapter,
        input(pointer_button(
            menu_item,
            egui::PointerButton::Primary,
            true,
        )),
        options,
    );
    let selected = show(
        context,
        adapter,
        input(pointer_button(
            menu_item,
            egui::PointerButton::Primary,
            false,
        )),
        options,
    );
    selected.events
}

pub(super) fn expected_selection() -> Vec<EguiFileTreeEvent> {
    vec![EguiFileTreeEvent::ContextMenuSelected(
        EguiFileTreeContextMenuSelection {
            row_id: "two".to_owned(),
            item_id: "inspect".to_owned(),
        },
    )]
}

pub(super) fn assert_no_disabled_selection(
    context: &egui::Context,
    adapter: &mut EguiFileTreeAdapter,
    disabled: &EguiFileTreeOptions,
) {
    let blocked = show(
        context,
        adapter,
        input(pointer_button(
            egui::pos2(20.0, 25.0),
            egui::PointerButton::Primary,
            true,
        )),
        disabled,
    );
    assert!(blocked.events.is_empty());
    let escaped = show(
        context,
        adapter,
        input(vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }]),
        disabled,
    );
    assert!(escaped.events.is_empty());
}
