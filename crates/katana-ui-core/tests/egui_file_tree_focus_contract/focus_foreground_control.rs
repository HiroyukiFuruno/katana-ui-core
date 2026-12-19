use super::*;

#[test]
fn shift_f10_does_not_open_an_old_tree_menu_after_another_control_takes_focus() -> Result<(), String>
{
    let context = egui::Context::default();
    let mut adapter =
        EguiFileTreeAdapter::new("file-tree-focus-contract").map_err(|error| error.to_string())?;
    let options = EguiFileTreeOptions::new(vec![FileTreeItem::new("readme", "README.md")])
        .context_menu_items(vec![ContextMenuPresentationItem::action(
            "inspect", "Inspect",
        )]);

    focus_tree_row(&context, &mut adapter, &options)?;
    let other_control_id = transfer_focus_to_other_control(&context, &mut adapter, &options)?;
    let (output, _, _) = frame(
        &context,
        &mut adapter,
        &options,
        vec![shift_f10()],
        true,
        false,
    )?;

    assert!(output.events.is_empty());
    assert_focus(
        &context,
        other_control_id,
        "Shift+F10 must not reopen a menu for a tree row that no longer owns egui focus",
    );
    Ok(())
}

pub(super) fn focus_tree_row(
    context: &egui::Context,
    adapter: &mut EguiFileTreeAdapter,
    options: &EguiFileTreeOptions,
) -> Result<(), String> {
    let (_, _, tree_origin) = frame(context, adapter, options, Vec::new(), false, false)?;
    let tree_row = tree_origin + TREE_ROW_HIT_OFFSET;
    for pressed in [true, false] {
        let _ = frame(
            context,
            adapter,
            options,
            pointer_button(tree_row, egui::PointerButton::Primary, pressed),
            false,
            false,
        )?;
    }
    if context.memory(|memory| memory.focused()).is_none() {
        return Err("the primary input did not focus the FileTree row".to_owned());
    }
    Ok(())
}

pub(super) fn assert_no_retained_menu(
    context: &egui::Context,
    adapter: &mut EguiFileTreeAdapter,
    options: &EguiFileTreeOptions,
    owner: &str,
) -> Result<(), String> {
    let (following, _, _) = frame(
        context,
        adapter,
        options,
        vec![pressed_key(egui::Key::Enter)],
        false,
        false,
    )?;
    assert!(
        following.events.is_empty(),
        "{owner} must not retain an opened menu"
    );
    Ok(())
}

pub(super) fn transfer_focus_to_other_control(
    context: &egui::Context,
    adapter: &mut EguiFileTreeAdapter,
    options: &EguiFileTreeOptions,
) -> Result<egui::Id, String> {
    let (_, other_control_id, _) = frame(context, adapter, options, Vec::new(), true, true)?;
    let other_control_id = other_control_id.ok_or_else(|| {
        "the separate control did not participate in the focus-transfer frame".to_owned()
    })?;
    assert_focus(
        context,
        other_control_id,
        "the separate control must own focus before keyboard routing",
    );
    Ok(other_control_id)
}

pub(super) fn assert_focus(context: &egui::Context, expected: egui::Id, message: &str) {
    assert_eq!(
        context.memory(|memory| memory.focused()),
        Some(expected),
        "{message}"
    );
}

pub(super) fn foreground_frame(
    context: &egui::Context,
    adapter: &mut EguiFileTreeAdapter,
    options: &EguiFileTreeOptions,
    events: Vec<egui::Event>,
    point: egui::Pos2,
) -> Result<EguiFileTreeOutput, String> {
    let mut output = Err("the foreground FileTree frame did not run".to_owned());
    let mut full_output = context.run_ui(raw_input(events), |ui| {
        output = adapter.show(ui, options).map_err(|error| error.to_string());
        show_foreground_pointer_owner(ui.ctx(), point);
    });
    full_output.textures_delta.clear();
    output
}

pub(super) fn show_foreground_pointer_owner(context: &egui::Context, point: egui::Pos2) {
    let _ = egui::Area::new(foreground_layer_id().id)
        .order(egui::Order::Foreground)
        .fixed_pos(point - FOREGROUND_POINTER_OFFSET)
        .show(context, |ui| {
            let _ = ui.allocate_exact_size(FOREGROUND_POINTER_SIZE, egui::Sense::click());
        });
}

pub(super) fn foreground_layer_id() -> egui::LayerId {
    egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::unique("file-tree-foreground-pointer-owner"),
    )
}

pub(super) fn raw_input(events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN_SIZE)),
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
