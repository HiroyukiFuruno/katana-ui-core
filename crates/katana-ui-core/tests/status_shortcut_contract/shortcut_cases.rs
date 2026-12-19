use katana_ui_core::atom::shortcut_combo::{
    KeyCombo, KeyKind, KeyModifiers, NamedKey, RuntimePlatform, ShortcutCombo, ShortcutPlatform,
    ShortcutPlatformProvider, ShortcutSeparator,
};

use katana_ui_core::molecule::shortcut_cheatsheet::{
    ShortcutCheatsheet, ShortcutCheatsheetAction, ShortcutCheatsheetEvent, ShortcutCheatsheetGroup,
    ShortcutCheatsheetItem, ShortcutCheatsheetLayout,
};

use katana_ui_core::render_model::{UiNode, UiSize, UiTone};

#[test]
fn shortcut_cheatsheet_filters_groups_and_emits_selection_event() {
    let open = KeyCombo::new(KeyModifiers::command_shift(), KeyKind::Char('o'));
    let close = KeyCombo::new(KeyModifiers::command_shift(), KeyKind::Char('w'));
    let mut sheet = ShortcutCheatsheet::new("Shortcuts")
        .group(
            ShortcutCheatsheetGroup::new("File")
                .item(ShortcutCheatsheetItem::new(
                    "open",
                    "Open file",
                    open.clone(),
                ))
                .item(ShortcutCheatsheetItem::new("close", "Close file", close)),
        )
        .group(
            ShortcutCheatsheetGroup::new("Navigation").item(ShortcutCheatsheetItem::new(
                "jump",
                "Jump to symbol",
                KeyCombo::new(KeyModifiers::control_shift(), KeyKind::Char('j')),
            )),
        )
        .query("open");

    assert_eq!(vec!["open"], visible_ids(&sheet));

    let event = sheet.apply_action(ShortcutCheatsheetAction::SelectShortcut("open".to_string()));
    assert_eq!(
        Some(ShortcutCheatsheetEvent::ShortcutSelected {
            id: "open".to_string(),
            combo: open
        }),
        event
    );

    let query_event = sheet.apply_action(ShortcutCheatsheetAction::SetQuery("file".to_string()));
    assert_eq!(
        Some(ShortcutCheatsheetEvent::QueryChanged("file".to_string())),
        query_event
    );
    assert_eq!(vec!["open", "close"], visible_ids(&sheet));
}

struct StaticPlatformProvider(RuntimePlatform);

#[path = "shortcut_cases/shortcut_combo_platform.rs"]
mod shortcut_combo_platform;
use shortcut_combo_platform::visible_ids;
