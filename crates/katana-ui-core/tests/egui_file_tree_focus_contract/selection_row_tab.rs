use super::*;

#[test]
fn tab_focused_first_row_dispatches_its_keyboard_context_selection_once() -> Result<(), String> {
    let context = egui::Context::default();
    let mut adapter =
        EguiFileTreeAdapter::new("file-tree-tab-first").map_err(|error| error.to_string())?;
    let options = two_row_options();

    focus_first_tree_row_by_tab(&context, &mut adapter, &options)?;
    assert_context_selection(
        &context,
        &mut adapter,
        &options,
        "one",
        "the first tab-focused row",
    )
}

#[test]
fn tab_moved_focus_dispatches_the_new_row_keyboard_context_selection_once() -> Result<(), String> {
    let context = egui::Context::default();
    let mut adapter =
        EguiFileTreeAdapter::new("file-tree-tab-next").map_err(|error| error.to_string())?;
    let options = two_row_options();

    focus_tree_row(&context, &mut adapter, &options)?;
    move_focus_by_tab(&context, &mut adapter, &options)?;
    assert_context_selection(
        &context,
        &mut adapter,
        &options,
        "two",
        "the row reached by Tab after a click",
    )
}

#[test]
fn disabled_tree_does_not_open_a_keyboard_menu_for_the_focused_row() -> Result<(), String> {
    let context = egui::Context::default();
    let mut adapter = EguiFileTreeAdapter::new("file-tree-disabled-keyboard")
        .map_err(|error| error.to_string())?;
    let options = two_row_options();

    focus_first_tree_row_by_tab(&context, &mut adapter, &options)?;
    let disabled = disabled_frame(&context, &mut adapter, &options, vec![shift_f10()])?;
    assert!(disabled.events.is_empty());
    let (following, _, _) = frame(
        &context,
        &mut adapter,
        &options,
        vec![pressed_key(egui::Key::Enter)],
        false,
        false,
    )?;
    assert!(
        following.events.is_empty(),
        "a disabled tree must not retain an opened menu"
    );
    Ok(())
}

#[test]
fn enabled_secondary_pointer_dispatches_its_row_selection_once() -> Result<(), String> {
    let context = egui::Context::default();
    let mut adapter = EguiFileTreeAdapter::new("file-tree-enabled-secondary")
        .map_err(|error| error.to_string())?;
    let options = two_row_options();

    let point = tree_row_point(&context, &mut adapter, &options)?;
    secondary_gesture(&context, &mut adapter, &options, point, false)?;
    assert_menu_enter_dispatches_once(&context, &mut adapter, &options, "one")
}

#[test]
fn discarded_selection_cannot_replay_a_section_or_divider() -> Result<(), String> {
    use katana_ui_core::render_model::UiContextMenuItemKind;
    for kind in [
        UiContextMenuItemKind::Section,
        UiContextMenuItemKind::Divider,
    ] {
        assert_directory_selection_across_discard(true, true, true, Some(kind))?;
    }
    Ok(())
}

pub(super) fn focus_first_tree_row_by_tab(
    context: &egui::Context,
    adapter: &mut EguiFileTreeAdapter,
    options: &EguiFileTreeOptions,
) -> Result<(), String> {
    let _ = frame(context, adapter, options, Vec::new(), false, false)?;
    move_focus_by_tab(context, adapter, options)
}

pub(super) fn move_focus_by_tab(
    context: &egui::Context,
    adapter: &mut EguiFileTreeAdapter,
    options: &EguiFileTreeOptions,
) -> Result<(), String> {
    let _ = frame(
        context,
        adapter,
        options,
        vec![pressed_key(egui::Key::Tab)],
        false,
        false,
    )?;
    if context.memory(|memory| memory.focused()).is_none() {
        return Err("Tab did not focus a FileTree row".to_owned());
    }
    Ok(())
}

pub(super) fn assert_context_selection(
    context: &egui::Context,
    adapter: &mut EguiFileTreeAdapter,
    options: &EguiFileTreeOptions,
    row_id: &str,
    focus_description: &str,
) -> Result<(), String> {
    let _ = frame(context, adapter, options, vec![shift_f10()], false, false)?;
    let (selected, _, _) = frame(
        context,
        adapter,
        options,
        vec![pressed_key(egui::Key::Enter)],
        false,
        false,
    )?;
    assert_eq!(selected.events, selection(row_id));
    let (following, _, _) = frame(context, adapter, options, Vec::new(), false, false)?;
    assert!(
        following.events.is_empty(),
        "{focus_description} must dispatch once"
    );
    Ok(())
}

pub(super) fn selection(row_id: &str) -> Vec<EguiFileTreeEvent> {
    selection_with_item(row_id, "inspect")
}

pub(super) fn selection_with_item(row_id: &str, item_id: &str) -> Vec<EguiFileTreeEvent> {
    vec![EguiFileTreeEvent::ContextMenuSelected(
        EguiFileTreeContextMenuSelection {
            row_id: row_id.to_owned(),
            item_id: item_id.to_owned(),
        },
    )]
}

pub(super) fn shift_f10() -> egui::Event {
    pressed_key_with_modifiers(egui::Key::F10, egui::Modifiers::SHIFT)
}
