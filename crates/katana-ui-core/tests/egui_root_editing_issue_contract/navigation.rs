use super::*;

#[test]
fn public_root_native_control_modifier_moves_by_word() {
    let modifier = egui::Modifiers {
        ctrl: true,
        command: true,
        ..egui::Modifiers::NONE
    };
    for shift in [false, true] {
        for (key, destination) in [(egui::Key::ArrowLeft, 6), (egui::Key::ArrowRight, 11)] {
            assert_navigation(
                "alpha beta gamma",
                key,
                egui::Modifiers { shift, ..modifier },
                destination,
            );
        }
    }
}

#[test]
fn public_root_modified_arrows_reach_word_line_and_document_boundaries() {
    for (text, key_code, modifier, destination) in [
        (
            "alpha beta gamma",
            egui::Key::ArrowLeft,
            egui::Modifiers::ALT,
            6,
        ),
        (
            "alpha beta gamma",
            egui::Key::ArrowRight,
            egui::Modifiers::ALT,
            11,
        ),
        (
            "one\nmiddle line\nthree",
            egui::Key::ArrowLeft,
            egui::Modifiers::COMMAND,
            4,
        ),
        (
            "one\nmiddle line\nthree",
            egui::Key::ArrowRight,
            egui::Modifiers::COMMAND,
            15,
        ),
        (
            "one\nmiddle line\nthree",
            egui::Key::ArrowUp,
            egui::Modifiers::COMMAND,
            0,
        ),
        (
            "one\nmiddle line\nthree",
            egui::Key::ArrowDown,
            egui::Modifiers::COMMAND,
            21,
        ),
    ] {
        for shift in [false, true] {
            assert_navigation(
                text,
                key_code,
                egui::Modifiers { shift, ..modifier },
                destination,
            );
        }
    }
}

fn assert_navigation(
    text: &str,
    key_code: egui::Key,
    modifier: egui::Modifiers,
    destination: usize,
) {
    let mut fixture = Fixture::new(text, (8, 8));
    let mut input = vec![egui::Event::ModifiersChanged(modifier)];
    input.extend([true, false].map(|pressed| egui::Event::Key {
        key: key_code,
        physical_key: Some(key_code),
        pressed,
        repeat: false,
        modifiers: modifier,
    }));
    let events = fixture.frame(input);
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
    let anchor = if modifier.shift { 8 } else { destination };
    assert_eq!(
        vec![(anchor, destination)],
        selections,
        "{key_code:?} {modifier:?}"
    );
    assert!(changed_values(&events).is_empty());
    assert!(fixture.frame(Vec::new()).is_empty());
}
