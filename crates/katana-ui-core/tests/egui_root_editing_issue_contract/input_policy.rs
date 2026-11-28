use super::*;
use katana_ui_core::atom::{TextAreaNewlineKey, TextAreaSubmitKey, TextAreaTabBehavior};
use katana_ui_core::text_surface::TextSurfaceInputPolicyPresentation;

type PolicyCase = (
    egui::Key,
    bool,
    TextAreaNewlineKey,
    TextAreaTabBehavior,
    Option<&'static str>,
    bool,
);

const POLICY_CASES: &[PolicyCase] = &[
    (
        egui::Key::Enter,
        false,
        TextAreaNewlineKey::Enter,
        TextAreaTabBehavior::MoveFocus,
        Some("\n"),
        false,
    ),
    (
        egui::Key::Enter,
        true,
        TextAreaNewlineKey::ShiftEnter,
        TextAreaTabBehavior::MoveFocus,
        Some("\n"),
        false,
    ),
    (
        egui::Key::Enter,
        false,
        TextAreaNewlineKey::ShiftEnter,
        TextAreaTabBehavior::MoveFocus,
        None,
        true,
    ),
    (
        egui::Key::Tab,
        false,
        TextAreaNewlineKey::Enter,
        TextAreaTabBehavior::InsertTab,
        Some("\t"),
        false,
    ),
    (
        egui::Key::Tab,
        false,
        TextAreaNewlineKey::Enter,
        TextAreaTabBehavior::MoveFocus,
        None,
        false,
    ),
];

#[test]
fn public_root_controlled_enter_shift_enter_and_tab_policy_survives_retain_and_sync() {
    for &(key_code, shift, newline, tab, expected, submits) in POLICY_CASES {
        let policy = TextSurfaceInputPolicyPresentation {
            submit_key: if submits {
                TextAreaSubmitKey::Enter
            } else {
                TextAreaSubmitKey::Disabled
            },
            newline_key: newline,
            tab_behavior: tab,
        };
        for synchronize in [false, true] {
            let mut value = presentation("document-a", "seed", (0, 4));
            value.text.input_policy = policy;
            assert_policy(value, synchronize, key_code, shift, expected, submits);
        }
    }
}

fn assert_policy(
    value: EguiTextCommandSurfacePresentation,
    synchronize: bool,
    key_code: egui::Key,
    shift: bool,
    expected: Option<&str>,
    submits: bool,
) {
    let mut fixture = Fixture::from_presentation(value.clone());
    if synchronize {
        fixture
            .root
            .synchronize_with_lease(lease(2, value, fixture.events.clone()))
            .expect("sync");
        fixture.frame(Vec::new());
    }
    let modifier = egui::Modifiers {
        shift,
        ..egui::Modifiers::NONE
    };
    let mut input = vec![egui::Event::ModifiersChanged(modifier)];
    input.extend([true, false].map(|pressed| egui::Event::Key {
        key: key_code,
        physical_key: Some(key_code),
        pressed,
        repeat: false,
        modifiers: modifier,
    }));
    let focused = fixture.context.memory(|memory| memory.focused());
    assert!(focused.is_some());
    let events = fixture.frame(input);
    assert_eq!(
        expected.into_iter().collect::<Vec<_>>(),
        changed_values(&events)
    );
    assert_eq!(
        usize::from(submits),
        events
            .iter()
            .filter(|event| matches!(event,
        TextSurfaceEvent::TextArea(TextAreaEvent::Submit(value)) if value == "seed"))
            .count()
    );
    if key_code == egui::Key::Tab {
        assert_tab_focus_and_followup(&mut fixture, focused, expected.is_some());
    }
    assert!(changed_values(&fixture.frame(Vec::new())).is_empty());
}

fn assert_tab_focus_and_followup(
    fixture: &mut Fixture,
    previous_focus: Option<egui::Id>,
    inserts: bool,
) {
    let focused = fixture.context.memory(|memory| memory.focused());
    if inserts {
        assert_eq!(previous_focus, focused);
        let followup = fixture.frame(vec![egui::Event::Text("X".into())]);
        assert_eq!(vec!["\tX"], changed_values(&followup));
    } else {
        assert_ne!(previous_focus, focused);
    }
}
