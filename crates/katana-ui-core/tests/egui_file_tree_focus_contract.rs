#![cfg(feature = "egui")]

use katana_ui_core::egui::context_menu::ContextMenuPresentationItem;
use katana_ui_core::egui::file_tree::{
    EguiFileTreeAdapter, EguiFileTreeContextMenuSelection, EguiFileTreeEvent, EguiFileTreeOptions,
    EguiFileTreeOutput,
};
use katana_ui_core::molecule::FileTreeItem;

const SCREEN_SIZE: egui::Vec2 = egui::vec2(360.0, 240.0);
const TREE_ROW_HIT_OFFSET: egui::Vec2 = egui::vec2(12.0, 8.0);
const CLIPPED_VIEWPORT_SIZE: egui::Vec2 = egui::vec2(4.0, 4.0);
const FOREGROUND_POINTER_OFFSET: egui::Vec2 = egui::vec2(4.0, 4.0);
const FOREGROUND_POINTER_SIZE: egui::Vec2 = egui::vec2(32.0, 24.0);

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
fn disabled_secondary_pointer_cannot_retain_a_menu_for_later_keyboard_dispatch()
-> Result<(), String> {
    let context = egui::Context::default();
    let mut adapter = EguiFileTreeAdapter::new("file-tree-disabled-secondary")
        .map_err(|error| error.to_string())?;
    let options = two_row_options();

    let point = tree_row_point(&context, &mut adapter, &options)?;
    secondary_gesture(&context, &mut adapter, &options, point, true)?;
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
        "a disabled secondary gesture must not retain an opened menu"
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
fn discarded_context_menu_input_replays_directory_selection_on_final_pass() -> Result<(), String> {
    for (discard, retained_row, retained_item) in [
        (false, true, true),
        (true, true, true),
        (true, false, true),
        (true, true, false),
    ] {
        assert_directory_selection_across_discard(discard, retained_row, retained_item, None)?;
    }
    Ok(())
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

fn assert_directory_selection_across_discard(
    discard: bool,
    retained_row: bool,
    retained_item: bool,
    replacement_kind: Option<katana_ui_core::render_model::UiContextMenuItemKind>,
) -> Result<(), String> {
    let context = egui::Context::default();
    let mut adapter = EguiFileTreeAdapter::new("file-tree-discard-selection")
        .map_err(|error| error.to_string())?;
    let options = EguiFileTreeOptions::new(vec![FileTreeItem::new(
        "target",
        "opaque-directory/target.md",
    )])
    .context_menu_items(vec![
        ContextMenuPresentationItem::action("open", "Open"),
        ContextMenuPresentationItem::action("delete", "Delete"),
    ]);

    let point = tree_row_point(&context, &mut adapter, &options)?;
    secondary_gesture(&context, &mut adapter, &options, point, false)?;
    let _ = frame(
        &context,
        &mut adapter,
        &options,
        vec![pressed_key(egui::Key::ArrowDown)],
        false,
        false,
    )?;

    let mut final_options = options.clone();
    if !retained_row {
        final_options.items.clear();
    }
    if !retained_item {
        final_options.context_menu_items.pop();
    }
    if let Some(kind) = replacement_kind {
        final_options.context_menu_items[1].kind = kind;
    }
    let enter = vec![pressed_key(egui::Key::Enter)];
    let final_pass = if discard {
        let (discarded_pass, final_pass) =
            discarded_frame(&context, &mut adapter, &options, &final_options, enter)?;
        assert_eq!(
            discarded_pass.events,
            selection_with_item("opaque-directory", "delete")
        );
        final_pass
    } else {
        frame(&context, &mut adapter, &options, enter, false, false)?.0
    };
    let expected = if retained_row && retained_item && replacement_kind.is_none() {
        selection_with_item("opaque-directory", "delete")
    } else {
        Vec::new()
    };
    assert_eq!(final_pass.events, expected);
    let (following, _, _) = frame(&context, &mut adapter, &options, Vec::new(), false, false)?;
    assert!(following.events.is_empty());
    Ok(())
}

#[test]
fn disabled_parent_defers_an_existing_menu_selection_until_reenabled() -> Result<(), String> {
    let context = egui::Context::default();
    let mut adapter = EguiFileTreeAdapter::new("file-tree-disabled-open-menu")
        .map_err(|error| error.to_string())?;
    let options = two_row_options();

    let point = tree_row_point(&context, &mut adapter, &options)?;
    secondary_gesture(&context, &mut adapter, &options, point, false)?;
    let disabled = disabled_frame(
        &context,
        &mut adapter,
        &options,
        vec![pressed_key(egui::Key::Enter)],
    )?;
    assert!(
        disabled.events.is_empty(),
        "a disabled parent must not dispatch menu actions"
    );
    assert_menu_enter_dispatches_once(&context, &mut adapter, &options, "one")
}

#[test]
fn clipped_out_secondary_pointer_cannot_open_a_file_tree_menu() -> Result<(), String> {
    let context = egui::Context::default();
    let mut adapter = EguiFileTreeAdapter::new("file-tree-clipped-secondary")
        .map_err(|error| error.to_string())?;
    let options = two_row_options();
    let point = tree_row_point(&context, &mut adapter, &options)?;

    clipped_secondary_gesture(&context, &mut adapter, &options, point)?;
    assert_no_retained_menu(&context, &mut adapter, &options, "a clipped-out row")
}

#[test]
fn foreground_owned_secondary_pointer_cannot_open_a_file_tree_menu() -> Result<(), String> {
    let context = egui::Context::default();
    let mut adapter = EguiFileTreeAdapter::new("file-tree-foreground-secondary")
        .map_err(|error| error.to_string())?;
    let options = two_row_options();
    let point = tree_row_point(&context, &mut adapter, &options)?;

    foreground_secondary_gesture(&context, &mut adapter, &options, point)?;
    assert_no_retained_menu(&context, &mut adapter, &options, "a foreground-owned row")
}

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

fn two_row_options() -> EguiFileTreeOptions {
    EguiFileTreeOptions::new(vec![
        FileTreeItem::new("one", "one.md"),
        FileTreeItem::new("two", "two.md"),
    ])
    .context_menu_items(vec![ContextMenuPresentationItem::action(
        "inspect", "Inspect",
    )])
}

fn focus_first_tree_row_by_tab(
    context: &egui::Context,
    adapter: &mut EguiFileTreeAdapter,
    options: &EguiFileTreeOptions,
) -> Result<(), String> {
    let _ = frame(context, adapter, options, Vec::new(), false, false)?;
    move_focus_by_tab(context, adapter, options)
}

fn move_focus_by_tab(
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

fn assert_context_selection(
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

fn selection(row_id: &str) -> Vec<EguiFileTreeEvent> {
    selection_with_item(row_id, "inspect")
}

fn selection_with_item(row_id: &str, item_id: &str) -> Vec<EguiFileTreeEvent> {
    vec![EguiFileTreeEvent::ContextMenuSelected(
        EguiFileTreeContextMenuSelection {
            row_id: row_id.to_owned(),
            item_id: item_id.to_owned(),
        },
    )]
}

fn focus_tree_row(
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

fn tree_row_point(
    context: &egui::Context,
    adapter: &mut EguiFileTreeAdapter,
    options: &EguiFileTreeOptions,
) -> Result<egui::Pos2, String> {
    let (_, _, tree_origin) = frame(context, adapter, options, Vec::new(), false, false)?;
    Ok(tree_origin + TREE_ROW_HIT_OFFSET)
}

fn secondary_gesture(
    context: &egui::Context,
    adapter: &mut EguiFileTreeAdapter,
    options: &EguiFileTreeOptions,
    point: egui::Pos2,
    disabled: bool,
) -> Result<(), String> {
    for pressed in [true, false] {
        let events = pointer_button(point, egui::PointerButton::Secondary, pressed);
        if disabled {
            let _ = disabled_frame(context, adapter, options, events)?;
        } else {
            let _ = frame(context, adapter, options, events, false, false)?;
        }
    }
    Ok(())
}

fn assert_menu_enter_dispatches_once(
    context: &egui::Context,
    adapter: &mut EguiFileTreeAdapter,
    options: &EguiFileTreeOptions,
    row_id: &str,
) -> Result<(), String> {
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
    assert!(following.events.is_empty());
    Ok(())
}

fn clipped_secondary_gesture(
    context: &egui::Context,
    adapter: &mut EguiFileTreeAdapter,
    options: &EguiFileTreeOptions,
    point: egui::Pos2,
) -> Result<(), String> {
    for pressed in [true, false] {
        let _ = clipped_frame(
            context,
            adapter,
            options,
            pointer_button(point, egui::PointerButton::Secondary, pressed),
        )?;
    }
    Ok(())
}

fn foreground_secondary_gesture(
    context: &egui::Context,
    adapter: &mut EguiFileTreeAdapter,
    options: &EguiFileTreeOptions,
    point: egui::Pos2,
) -> Result<(), String> {
    let _ = foreground_frame(context, adapter, options, Vec::new(), point)?;
    let _ = foreground_frame(context, adapter, options, Vec::new(), point)?;
    if context.layer_id_at(point) != Some(foreground_layer_id()) {
        return Err("the foreground control did not own the pointer coordinate".to_owned());
    }
    for pressed in [true, false] {
        let _ = foreground_frame(
            context,
            adapter,
            options,
            pointer_button(point, egui::PointerButton::Secondary, pressed),
            point,
        )?;
    }
    Ok(())
}

fn assert_no_retained_menu(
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

fn transfer_focus_to_other_control(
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

fn assert_focus(context: &egui::Context, expected: egui::Id, message: &str) {
    assert_eq!(
        context.memory(|memory| memory.focused()),
        Some(expected),
        "{message}"
    );
}

fn frame(
    context: &egui::Context,
    adapter: &mut EguiFileTreeAdapter,
    options: &EguiFileTreeOptions,
    events: Vec<egui::Event>,
    show_other_control: bool,
    request_other_focus: bool,
) -> Result<(EguiFileTreeOutput, Option<egui::Id>, egui::Pos2), String> {
    let mut output = Err("the FileTree frame did not run".to_owned());
    let mut other_control_id = None;
    let mut tree_origin = None;
    let mut full_output = context.run_ui(raw_input(events), |ui| {
        if show_other_control {
            let other_control = ui.add(egui::Button::new("separate focus owner"));
            other_control_id = Some(other_control.id);
            if request_other_focus {
                other_control.request_focus();
            }
        }
        tree_origin = Some(ui.cursor().left_top());
        output = adapter.show(ui, options).map_err(|error| error.to_string());
    });
    full_output.textures_delta.clear();
    let tree_origin = tree_origin.ok_or_else(|| "the FileTree frame did not run".to_owned())?;
    Ok((output?, other_control_id, tree_origin))
}

fn disabled_frame(
    context: &egui::Context,
    adapter: &mut EguiFileTreeAdapter,
    options: &EguiFileTreeOptions,
    events: Vec<egui::Event>,
) -> Result<EguiFileTreeOutput, String> {
    let mut output = Err("the disabled FileTree frame did not run".to_owned());
    let mut full_output = context.run_ui(raw_input(events), |ui| {
        ui.add_enabled_ui(false, |ui| {
            output = adapter.show(ui, options).map_err(|error| error.to_string());
        });
    });
    full_output.textures_delta.clear();
    output
}

fn discarded_frame(
    context: &egui::Context,
    adapter: &mut EguiFileTreeAdapter,
    options: &EguiFileTreeOptions,
    final_options: &EguiFileTreeOptions,
    events: Vec<egui::Event>,
) -> Result<(EguiFileTreeOutput, EguiFileTreeOutput), String> {
    let mut outputs = Vec::new();
    let mut pass = 0;
    let mut full_output = context.run_ui(raw_input(events), |ui| {
        let projection = if pass == 0 { options } else { final_options };
        outputs.push(
            adapter
                .show(ui, projection)
                .map_err(|error| error.to_string()),
        );
        if pass == 0 {
            ui.ctx().request_discard("replay file tree selection");
        }
        pass += 1;
    });
    full_output.textures_delta.clear();
    if pass != 2 {
        return Err(format!("expected a discard retry, got {pass} passes"));
    }
    let mut outputs = outputs.into_iter();
    Ok((
        outputs.next().ok_or("missing discarded pass")??,
        outputs.next().ok_or("missing final pass")??,
    ))
}

fn clipped_frame(
    context: &egui::Context,
    adapter: &mut EguiFileTreeAdapter,
    options: &EguiFileTreeOptions,
    events: Vec<egui::Event>,
) -> Result<EguiFileTreeOutput, String> {
    let mut output = Err("the clipped FileTree frame did not run".to_owned());
    let mut full_output = context.run_ui(raw_input(events), |ui| {
        ui.set_clip_rect(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            CLIPPED_VIEWPORT_SIZE,
        ));
        output = adapter.show(ui, options).map_err(|error| error.to_string());
    });
    full_output.textures_delta.clear();
    output
}

fn foreground_frame(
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

fn show_foreground_pointer_owner(context: &egui::Context, point: egui::Pos2) {
    let _ = egui::Area::new(foreground_layer_id().id)
        .order(egui::Order::Foreground)
        .fixed_pos(point - FOREGROUND_POINTER_OFFSET)
        .show(context, |ui| {
            let _ = ui.allocate_exact_size(FOREGROUND_POINTER_SIZE, egui::Sense::click());
        });
}

fn foreground_layer_id() -> egui::LayerId {
    egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::unique("file-tree-foreground-pointer-owner"),
    )
}

fn raw_input(events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN_SIZE)),
        events,
        ..egui::RawInput::default()
    }
}

fn pointer_button(pos: egui::Pos2, button: egui::PointerButton, pressed: bool) -> Vec<egui::Event> {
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

fn shift_f10() -> egui::Event {
    pressed_key_with_modifiers(egui::Key::F10, egui::Modifiers::SHIFT)
}

fn pressed_key(key: egui::Key) -> egui::Event {
    pressed_key_with_modifiers(key, egui::Modifiers::NONE)
}

fn pressed_key_with_modifiers(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}
