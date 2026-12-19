use super::*;

#[test]
fn public_root_sizing_pass_keeps_disabled_terminal_quarantined() {
    let mut fixture = Fixture::new("before", (0, 0));
    fixture.frame(vec![preedit("旧かな")]);
    synchronize_disabled_binding(&mut fixture);
    assert!(fixture.frame_with_sizing(vec![commit("旧確定")]).is_empty());

    synchronize(&mut fixture, 3, presentation("document-b", "after", (0, 0)));
    fixture.frame(Vec::new());
    assert!(changed_values(&fixture.frame(vec![commit("旧確定")])).is_empty());
    assert_eq!(Some("after"), fixture.last_value.as_deref());
    assert!(changed_values(&fixture.frame(vec![preedit("新かな")])).is_empty());
    assert_eq!(
        vec!["新確定after"],
        changed_values(&fixture.frame(vec![commit("新確定")]))
    );
}

#[test]
fn public_root_disabled_surface_does_not_consume_terminal_owned_by_another_response() {
    let mut fixture = Fixture::new("before", (0, 0));
    fixture.frame(vec![preedit("旧かな")]);
    synchronize_disabled_binding(&mut fixture);
    fixture.frame(Vec::new());
    fixture.frame_with_foreign_focus(Vec::new(), true);
    assert!(
        fixture
            .frame_with_foreign_focus(vec![commit("他入力")], true)
            .is_empty()
    );
    assert_eq!("他入力", fixture.foreign_value);

    synchronize(&mut fixture, 3, presentation("document-b", "after", (0, 0)));
    fixture.frame(Vec::new());
    assert!(changed_values(&fixture.frame(vec![preedit("新かな")])).is_empty());
    assert_eq!(
        vec!["新確定after"],
        changed_values(&fixture.frame(vec![commit("新確定")]))
    );
}

#[test]
fn public_root_same_binding_reprojection_preserves_in_flight_ime() {
    let mut fixture = Fixture::new("before", (0, 0));
    fixture.frame(vec![preedit("かな")]);
    let mut next = presentation("document-a", "before", (0, 0));
    next.text.focus_request = None;
    fixture
        .root
        .synchronize_with_lease(lease(2, next, fixture.events.clone()))
        .expect("same binding");
    fixture.frame(Vec::new());
    let committed = fixture.frame(vec![commit("正")]);
    assert_eq!(vec!["正before"], changed_values(&committed));
    assert_eq!(
        1,
        committed
            .iter()
            .filter(|event| matches!(event,
        TextSurfaceEvent::TextArea(TextAreaEvent::ImeCommit(text)) if text == "正"))
            .count()
    );
    assert!(fixture.frame(Vec::new()).is_empty());
}

#[test]
fn public_root_initial_uncontrolled_binding_reprojection_preserves_composition() {
    let mut initial = presentation("placeholder", "before", (0, 0));
    initial.text_state_id = None;
    let mut fixture = Fixture::from_presentation(initial.clone());
    fixture.frame(vec![preedit("かな")]);
    initial.text.focus_request = None;
    fixture
        .root
        .synchronize_with_lease(lease(2, initial, fixture.events.clone()))
        .expect("uncontrolled sync");
    fixture.frame(Vec::new());
    assert_eq!(
        vec!["正before"],
        changed_values(&fixture.frame(vec![commit("正")]))
    );
}

#[path = "ime_binding/binding_public_root.rs"]
mod binding_public_root;
use binding_public_root::{commit, synchronize, synchronize_disabled_binding};
