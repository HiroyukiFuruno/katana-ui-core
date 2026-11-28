//! Retained actual-egui FileTree surface with a generic context-menu contract.
//!
//! The host supplies opaque tree rows and opaque menu items.  KUC owns row hit
//! testing, focus, menu placement, and stale-projection rejection.

use crate::egui::context_menu::{
    ContextMenuAdapterError, ContextMenuPaintStyle, ContextMenuPresentation,
    ContextMenuPresentationItem, ContextMenuRasterStyle, EguiContextMenuAdapter,
};
use crate::egui::text_surface::TextSurfaceContextTargetAnchor;
use crate::molecule::structured::{FileTree, FileTreeItem, FileTreeReadOnlyRow, FileTreeState};
use crate::render_model::UiRect;
use crate::text_raster::PlatformTextRasterConfig;
use crate::text_selection::UiTextSelectionRange;
use crate::theme::{FontFamily, FontToken};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

#[path = "file_tree_adapter.rs"]
mod file_tree_adapter;
#[cfg(test)]
#[path = "file_tree_tests.rs"]
mod file_tree_tests;
#[path = "file_tree_types.rs"]
mod file_tree_types;

pub use file_tree_adapter::EguiFileTreeAdapter;
pub use file_tree_types::{
    EguiFileTreeContextMenuSelection, EguiFileTreeEvent, EguiFileTreeOptions, EguiFileTreeOutput,
};

pub(super) use file_tree_types::{FileTreeSnapshot, OpenContextMenuTarget};

const MENU_FONT_SIZE_PX: f32 = 13.0;
const MENU_FONT_WEIGHT: u16 = 400;
const MENU_LINE_HEIGHT_PX: f32 = 18.0;
const OPAQUE_ALPHA: u8 = 255;
const ROW_BACKGROUND_CHANNELS: [u8; 3] = [35, 37, 43];
const ROW_SELECTED_CHANNELS: [u8; 3] = [53, 78, 112];
const ROW_TEXT_CHANNELS: [u8; 3] = [230, 232, 238];
const DISABLED_CHANNELS: [u8; 3] = [120, 122, 128];

pub(super) const ROW_BACKGROUND_RGBA: egui::Color32 = egui::Color32::from_rgb(
    ROW_BACKGROUND_CHANNELS[0],
    ROW_BACKGROUND_CHANNELS[1],
    ROW_BACKGROUND_CHANNELS[2],
);
pub(super) const ROW_SELECTED_RGBA: egui::Color32 = egui::Color32::from_rgb(
    ROW_SELECTED_CHANNELS[0],
    ROW_SELECTED_CHANNELS[1],
    ROW_SELECTED_CHANNELS[2],
);
pub(super) const ROW_TEXT_COLOR: egui::Color32 = egui::Color32::from_rgb(
    ROW_TEXT_CHANNELS[0],
    ROW_TEXT_CHANNELS[1],
    ROW_TEXT_CHANNELS[2],
);

pub(super) fn row_projection_fingerprint(row: &FileTreeReadOnlyRow) -> u64 {
    let mut hasher = DefaultHasher::new();
    row.id.hash(&mut hasher);
    row.label.hash(&mut hasher);
    row.icon.hash(&mut hasher);
    hasher.finish()
}

pub(super) fn pointer_anchor(rect: egui::Rect, ui: &egui::Ui) -> TextSurfaceContextTargetAnchor {
    let pointer = ui.input(|input| input.pointer.interact_pos().unwrap_or(rect.left_top()));
    TextSurfaceContextTargetAnchor::pointer(
        pointer.x.round() as i32,
        pointer.y.round() as i32,
        UiTextSelectionRange::caret(0),
        ui_rect(ui.ctx().content_rect()),
    )
}

pub(super) fn keyboard_anchor(rect: egui::Rect, ui: &egui::Ui) -> TextSurfaceContextTargetAnchor {
    TextSurfaceContextTargetAnchor::selection_or_caret(
        UiTextSelectionRange::caret(0),
        ui_rect(rect),
        ui_rect(ui.ctx().content_rect()),
    )
}

fn ui_rect(rect: egui::Rect) -> UiRect {
    UiRect::new(
        rect.left().round() as i32,
        rect.top().round() as i32,
        rect.width().ceil() as u32,
        rect.height().ceil() as u32,
    )
}

pub(super) fn keyboard_context_requested(ui: &egui::Ui) -> bool {
    ui.input(|input| {
        input.events.iter().any(|event| {
            matches!(
                event,
                egui::Event::Key {
                    key: egui::Key::F10,
                    pressed: true,
                    modifiers,
                    ..
                } if modifiers.shift
            )
        })
    })
}

pub(super) fn secondary_pointer_press(ui: &egui::Ui, bounds: egui::Rect) -> bool {
    ui.input(|input| {
        input.events.iter().any(|event| {
            matches!(
                event,
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Secondary,
                    pressed: true,
                    ..
                } if bounds.contains(*pos)
            )
        })
    })
}

fn raster_style() -> ContextMenuRasterStyle {
    ContextMenuRasterStyle {
        font: FontToken {
            name: "egui-file-tree-menu".to_owned(),
            family: FontFamily::Proportional,
            size: MENU_FONT_SIZE_PX,
            weight: MENU_FONT_WEIGHT,
        },
        text_color_rgba: [
            ROW_TEXT_CHANNELS[0],
            ROW_TEXT_CHANNELS[1],
            ROW_TEXT_CHANNELS[2],
            OPAQUE_ALPHA,
        ],
        icon_color_rgba: [
            ROW_TEXT_CHANNELS[0],
            ROW_TEXT_CHANNELS[1],
            ROW_TEXT_CHANNELS[2],
            OPAQUE_ALPHA,
        ],
        line_height_px: MENU_LINE_HEIGHT_PX,
    }
}

const fn paint_style() -> ContextMenuPaintStyle {
    ContextMenuPaintStyle {
        background_rgba: [
            ROW_BACKGROUND_CHANNELS[0],
            ROW_BACKGROUND_CHANNELS[1],
            ROW_BACKGROUND_CHANNELS[2],
            OPAQUE_ALPHA,
        ],
        highlighted_rgba: [
            ROW_SELECTED_CHANNELS[0],
            ROW_SELECTED_CHANNELS[1],
            ROW_SELECTED_CHANNELS[2],
            OPAQUE_ALPHA,
        ],
        disabled_rgba: [
            DISABLED_CHANNELS[0],
            DISABLED_CHANNELS[1],
            DISABLED_CHANNELS[2],
            OPAQUE_ALPHA,
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options() -> EguiFileTreeOptions {
        EguiFileTreeOptions::new(vec![
            FileTreeItem::new("one", "one.md"),
            FileTreeItem::new("two", "two.md"),
        ])
        .context_menu_items(vec![ContextMenuPresentationItem::action(
            "inspect", "Inspect",
        )])
    }

    fn input(events: Vec<egui::Event>) -> egui::RawInput {
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(360.0, 240.0),
            )),
            events,
            ..egui::RawInput::default()
        }
    }

    fn pointer_button(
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

    fn show(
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

    fn select_second_menu_item(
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

    fn expected_selection() -> Vec<EguiFileTreeEvent> {
        vec![EguiFileTreeEvent::ContextMenuSelected(
            EguiFileTreeContextMenuSelection {
                row_id: "two".to_owned(),
                item_id: "inspect".to_owned(),
            },
        )]
    }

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
                egui::pos2(12.0, 8.0),
                egui::PointerButton::Primary,
                true,
            )),
            disabled,
        );
        let _ = show(
            context,
            adapter,
            input(pointer_button(
                egui::pos2(12.0, 8.0),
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

    fn assert_no_disabled_selection(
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
}
