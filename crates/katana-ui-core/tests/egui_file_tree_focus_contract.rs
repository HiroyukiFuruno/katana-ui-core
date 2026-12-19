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

fn pressed_key_with_modifiers(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

#[path = "egui_file_tree_focus_contract/menu_selection_directory.rs"]
mod menu_selection_directory;
use menu_selection_directory::{
    assert_directory_selection_across_discard, assert_menu_enter_dispatches_once, disabled_frame,
    tree_row_point, two_row_options,
};

#[path = "egui_file_tree_focus_contract/focus_foreground_control.rs"]
mod focus_foreground_control;
use focus_foreground_control::{
    assert_no_retained_menu, focus_tree_row, foreground_frame, foreground_layer_id, pointer_button,
    raw_input,
};

#[path = "egui_file_tree_focus_contract/selection_row_tab.rs"]
mod selection_row_tab;
use selection_row_tab::{selection, selection_with_item, shift_f10};

#[path = "egui_file_tree_focus_contract/secondary_cannot_menu.rs"]
mod secondary_cannot_menu;
use secondary_cannot_menu::{frame, pressed_key, secondary_gesture};
