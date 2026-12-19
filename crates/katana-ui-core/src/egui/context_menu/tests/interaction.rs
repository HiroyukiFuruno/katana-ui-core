use super::*;

#[test]
fn context_menu_keyboard_actions_follows_navigation_and_submenu_control_paths() {
    let context = egui::Context::default();
    let items = vec![
        ContextMenuPresentationItem::action("first", "first"),
        ContextMenuPresentationItem::action("second", "second"),
    ];
    let mut submenu_path = vec![0];
    let mut type_ahead = ContextMenuTypeAheadBuffer::new(1000);
    assert!(
        !collect_keyboard_actions(
            &context,
            vec![pressed_key_event(egui::Key::ArrowDown)],
            &items,
            &mut submenu_path,
            &[0],
            &mut type_ahead
        )
        .is_empty()
    );
    for (key, index) in [
        (egui::Key::ArrowUp, 1),
        (egui::Key::Home, 0),
        (egui::Key::End, 1),
    ] {
        assert!(
            matches!(collect_keyboard_actions(&context, vec![pressed_key_event(key)], &items, &mut submenu_path, &[0], &mut type_ahead).first(), Some(ContextMenuAction::Highlight { path }) if path.last() == Some(&index))
        );
    }
    assert!(
        matches!(collect_keyboard_actions(&context, vec![pressed_key_event(egui::Key::Enter)], &items, &mut submenu_path, &[0], &mut type_ahead).first(), Some(ContextMenuAction::Activate { path }) if path == &vec![0])
    );
    assert!(
        matches!(collect_keyboard_actions(&context, vec![pressed_key_event(egui::Key::Space)], &items, &mut submenu_path, &[0], &mut type_ahead).first(), Some(ContextMenuAction::Activate { path }) if path == &vec![0])
    );
    assert!(
        collect_keyboard_actions(
            &context,
            vec![pressed_key_event(egui::Key::Enter)],
            &items,
            &mut submenu_path,
            &[],
            &mut type_ahead
        )
        .is_empty()
    );
    assert!(
        matches!(collect_keyboard_actions(&context, vec![pressed_key_event(egui::Key::ArrowRight)], &items, &mut submenu_path, &[0], &mut type_ahead).first(), Some(ContextMenuAction::OpenSubmenu { path }) if path == &vec![0])
    );
    submenu_path = vec![0, 1];
    assert!(
        collect_keyboard_actions(
            &context,
            vec![pressed_key_event(egui::Key::ArrowLeft)],
            &items,
            &mut submenu_path,
            &[0],
            &mut type_ahead
        )
        .is_empty()
    );
    assert_eq!(vec![0], submenu_path);
    assert!(matches!(
        collect_keyboard_actions(
            &context,
            vec![pressed_key_event(egui::Key::Escape)],
            &items,
            &mut Vec::new(),
            &[0],
            &mut type_ahead
        )
        .first(),
        Some(ContextMenuAction::Close {
            reason: crate::molecule::selection::ContextMenuCloseReason::Escape
        })
    ));
    assert_eq!(
        collect_keyboard_actions(
            &context,
            vec![egui::Event::Text("sec".to_owned())],
            &items,
            &mut Vec::new(),
            &[],
            &mut ContextMenuTypeAheadBuffer::new(1000)
        ),
        vec![ContextMenuAction::TypeAhead {
            prefix: "sec".to_owned()
        }]
    );
    assert!(
        collect_keyboard_actions(
            &context,
            vec![pressed_key_event(egui::Key::Tab)],
            &items,
            &mut Vec::new(),
            &[],
            &mut ContextMenuTypeAheadBuffer::new(1000)
        )
        .is_empty()
    );
}

#[path = "interaction/menu_context_anchor.rs"]
mod menu_context_anchor;
