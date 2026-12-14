use super::*;

const KEYBOARD_SURFACE_ORIGIN: egui::Pos2 = egui::pos2(11.2, 17.8);
const KEYBOARD_SURFACE_SIZE: egui::Vec2 = egui::vec2(240.0, 48.0);
const KEYBOARD_ROW_HEIGHT: f32 = 24.0;
const KEYBOARD_VIEWPORT_SIZE: egui::Vec2 = egui::vec2(640.0, 320.0);

#[test]
fn keyboard_menu_uses_the_focused_row_projection() -> Result<(), String> {
    let context = egui::Context::default();
    let options = EguiFileTreeOptions::new(vec![FileTreeItem::new("readme", "README.md")]);
    let snapshot = FileTreeSnapshot::from_options(&options, &FileTreeState::default());
    let mut adapter =
        EguiFileTreeAdapter::new("file-tree-keyboard-menu").map_err(|error| error.to_string())?;
    focus_row(&context, &adapter, "readme");
    open_keyboard_menu_frame(&context, &mut adapter, &snapshot);
    assert_open_row(&adapter, &snapshot)
}

fn focus_row(context: &egui::Context, adapter: &EguiFileTreeAdapter, row_id: &str) {
    context.memory_mut(|memory| memory.request_focus(adapter.id.with(("row", row_id))));
}

fn open_keyboard_menu_frame(
    context: &egui::Context,
    adapter: &mut EguiFileTreeAdapter,
    snapshot: &FileTreeSnapshot,
) {
    let surface = egui::Rect::from_min_size(KEYBOARD_SURFACE_ORIGIN, KEYBOARD_SURFACE_SIZE);
    crate::egui::run_ui_discard(context, keyboard_menu_input(), |ui| {
        egui::CentralPanel::default().show(ui, |ui| {
            let row = &snapshot.rows[0];
            let response = ui.interact(
                surface,
                adapter.id.with(("row", &row.id)),
                egui::Sense::click(),
            );
            adapter.open_keyboard_menu(
                ui,
                snapshot,
                surface,
                KEYBOARD_ROW_HEIGHT,
                response.has_focus().then_some(row.id.as_str()),
            );
        });
    });
}

fn keyboard_menu_input() -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            KEYBOARD_VIEWPORT_SIZE,
        )),
        events: vec![egui::Event::Key {
            key: egui::Key::F10,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::SHIFT,
        }],
        ..egui::RawInput::default()
    }
}

fn assert_open_row(
    adapter: &EguiFileTreeAdapter,
    snapshot: &FileTreeSnapshot,
) -> Result<(), String> {
    let open = adapter
        .open_context_menu
        .as_ref()
        .ok_or_else(|| "Shift+F10 should open the focused row menu".to_owned())?;
    assert_eq!("readme", open.row_id);
    assert!(snapshot.contains_projection(open));
    Ok(())
}
use crate::molecule::FileTreeItem;

#[test]
fn selection_replay_requires_a_distinct_enabled_pass() -> Result<(), String> {
    let context = egui::Context::default();
    let adapter =
        EguiFileTreeAdapter::new("file-tree-replay-pass").map_err(|error| error.to_string())?;
    let options = EguiFileTreeOptions::new(vec![FileTreeItem::new("readme", "README.md")])
        .context_menu_items(vec![
            crate::egui::context_menu::ContextMenuPresentationItem::action("open", "Open"),
        ]);
    let snapshot = FileTreeSnapshot::from_options(&options, &FileTreeState::default());
    let event = EguiFileTreeEvent::ContextMenuSelected(EguiFileTreeContextMenuSelection {
        row_id: "readme".to_owned(),
        item_id: "open".to_owned(),
    });
    let mut passes = 0;
    crate::egui::run_ui_discard(&context, egui::RawInput::default(), |ui| {
        passes += 1;
        if passes == 1 {
            adapter.record_current_pass_events(ui.ctx(), std::slice::from_ref(&event), &snapshot);
            assert!(
                adapter
                    .take_valid_replay_events(ui, &snapshot, &options)
                    .is_empty()
            );
            ui.ctx().request_discard("retry with disabled FileTree");
        } else {
            ui.add_enabled_ui(false, |ui| {
                assert!(
                    adapter
                        .take_valid_replay_events(ui, &snapshot, &options)
                        .is_empty()
                );
            });
            assert!(
                adapter
                    .take_valid_replay_events(ui, &snapshot, &options)
                    .is_empty()
            );
        }
    });
    assert_eq!(passes, 2);
    Ok(())
}

#[test]
fn selection_replay_drops_missing_rows_and_delivers_enabled_item() -> Result<(), String> {
    let context = egui::Context::default();
    let adapter =
        EguiFileTreeAdapter::new("file-tree-replay-enabled").map_err(|error| error.to_string())?;
    let options = EguiFileTreeOptions::new(vec![FileTreeItem::new("readme", "README.md")])
        .context_menu_items(vec![
            crate::egui::context_menu::ContextMenuPresentationItem::action("open", "Open"),
        ]);
    let snapshot = FileTreeSnapshot::from_options(&options, &FileTreeState::default());
    let event = EguiFileTreeEvent::ContextMenuSelected(EguiFileTreeContextMenuSelection {
        row_id: "readme".to_owned(),
        item_id: "open".to_owned(),
    });
    let missing_row = EguiFileTreeEvent::ContextMenuSelected(EguiFileTreeContextMenuSelection {
        row_id: "missing".to_owned(),
        item_id: "open".to_owned(),
    });
    let mut passes = 0;
    let mut delivered = Vec::new();
    crate::egui::run_ui_discard(&context, egui::RawInput::default(), |ui| {
        passes += 1;
        if passes == 1 {
            adapter.record_current_pass_events(
                ui.ctx(),
                &[missing_row.clone(), event.clone()],
                &snapshot,
            );
            ui.ctx().request_discard("replay enabled item");
        } else {
            delivered = adapter.take_valid_replay_events(ui, &snapshot, &options);
        }
    });
    assert_eq!(passes, 2);
    assert_eq!(delivered, vec![event]);
    Ok(())
}

#[test]
fn command_without_an_open_row_cannot_emit_a_file_tree_selection() {
    let options = EguiFileTreeOptions::new(vec![FileTreeItem::new("readme", "README.md")]);
    let snapshot = FileTreeSnapshot::from_options(&options, &FileTreeState::default());
    let event = crate::molecule::selection::ContextMenuEvent::ItemSelected {
        command: "open".to_owned(),
        path: vec![0],
    };
    assert!(selected_events(vec![event], &mut None, &snapshot).is_empty());
}

#[test]
fn selected_row_paints_the_selection_color_in_the_row_bounds() {
    let context = egui::Context::default();
    let options = EguiFileTreeOptions::new(vec![FileTreeItem::new("readme", "README.md")]);
    let snapshot = FileTreeSnapshot::from_options(&options, &FileTreeState::default());
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(240.0, 48.0));
    for (selected, expected) in [(true, ROW_SELECTED_RGBA), (false, ROW_BACKGROUND_RGBA)] {
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(640.0, 320.0),
                )),
                ..egui::RawInput::default()
            },
            |ui| paint_row(ui, &snapshot.rows[0], rect, selected),
        );
        assert!(
            output.shapes.iter().any(|shape| matches!(
                &shape.shape,
                egui::Shape::Rect(shape) if shape.rect == rect && shape.fill == expected
            )),
            "expected {expected:?} in {rect:?}, got {:?}",
            output.shapes
        );
        output.textures_delta.clear();
    }
}
