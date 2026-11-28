use super::*;

type DeletionCase = (
    &'static str,
    (usize, usize),
    egui::Key,
    Option<&'static str>,
    usize,
);
const CASES: &[DeletionCase] = &[
    ("seed", (0, 0), egui::Key::Delete, Some("eed"), 0),
    ("seed", (4, 4), egui::Key::Delete, None, 4),
    ("seed", (4, 4), egui::Key::Backspace, Some("see"), 3),
    ("seed", (0, 0), egui::Key::Backspace, None, 0),
    ("seed", (1, 3), egui::Key::Delete, Some("sd"), 1),
    ("seed", (1, 3), egui::Key::Backspace, Some("sd"), 1),
    ("日⭐️本", (3, 3), egui::Key::Delete, Some("日本"), 3),
    ("日⭐️本", (9, 9), egui::Key::Backspace, Some("日本"), 3),
    ("👩‍💻x", (0, 0), egui::Key::Delete, Some("x"), 0),
];

#[test]
fn public_root_delete_and_backspace_preserve_direction_caret_and_graphemes() {
    for &(text, selection, key_code, expected, caret) in CASES {
        let mut fixture = Fixture::new(text, selection);
        let events = fixture.frame(key(key_code));
        assert_eq!(
            expected.into_iter().collect::<Vec<_>>(),
            changed_values(&events),
            "{text} {key_code:?}"
        );
        let selections: Vec<_> = events
            .iter()
            .filter_map(|event| match event {
                TextSurfaceEvent::SelectionChanged {
                    selection_start,
                    selection_end,
                } => Some((*selection_start, *selection_end)),
                _ => None,
            })
            .collect();
        if expected.is_some() && selection != (caret, caret) {
            assert_eq!(vec![(caret, caret)], selections, "{text} {key_code:?}");
        } else {
            assert!(selections.is_empty());
        }
        let expected_value = expected.unwrap_or(text);
        let character_caret = expected_value[..caret].chars().count();
        assert_eq!(Some(expected_value), fixture.last_value.as_deref());
        assert_eq!(
            Some((character_caret, character_caret)),
            fixture.last_selection
        );
        assert!(
            !events
                .iter()
                .any(|event| matches!(event, TextSurfaceEvent::HistoryRequested(_)))
        );
        assert!(fixture.frame(Vec::new()).is_empty());
    }
}

#[test]
fn public_root_readonly_delete_and_backspace_do_not_edit_or_move_selection() {
    for key_code in [egui::Key::Delete, egui::Key::Backspace] {
        let mut value = presentation("readonly", "日⭐️本", (0, 9));
        value.text.readonly = true;
        let mut fixture = Fixture::from_presentation(value);
        let events = fixture.frame(key(key_code));
        assert!(changed_values(&events).is_empty());
        assert!(!events.iter().any(|event| matches!(
            event,
            TextSurfaceEvent::SelectionChanged { .. } | TextSurfaceEvent::HistoryRequested(_)
        )));
        assert!(fixture.frame(Vec::new()).is_empty());
    }
}
