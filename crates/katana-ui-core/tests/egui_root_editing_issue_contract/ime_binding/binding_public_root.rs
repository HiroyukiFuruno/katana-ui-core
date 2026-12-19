use super::*;

#[test]
fn public_root_binding_switch_rejects_old_ime_commit_without_host_refocus() {
    for (identity, value) in [
        (Some("document-b"), "after"),
        (Some("same-path-new-identity"), "after"),
        (Some("unloaded-document"), ""),
        (None, ""),
    ] {
        let mut fixture = Fixture::new("before", (0, 0));
        fixture.frame(vec![preedit("かな")]);
        let mut next = presentation("placeholder", value, (0, 0));
        next.text_state_id = identity.map(UiStateId::new);
        next.text.focus_request = None;
        fixture
            .root
            .synchronize_with_lease(lease(2, next, fixture.events.clone()))
            .expect("switch");
        fixture.frame(Vec::new());
        let before = fixture.root.ui_selection_before_input().snapshot().cloned();
        let before_ax = (fixture.last_value.clone(), fixture.last_selection);
        let stale = fixture.frame(vec![commit("旧")]);
        assert_eq!(
            before,
            fixture.root.ui_selection_before_input().snapshot().cloned()
        );
        assert_eq!(
            before_ax,
            (fixture.last_value.clone(), fixture.last_selection)
        );
        assert!(changed_values(&stale).is_empty(), "{identity:?}");
        assert!(!stale.iter().any(|event| matches!(
            event,
            TextSurfaceEvent::TextArea(TextAreaEvent::ImeCommit(_))
        )));
        fixture.frame(vec![preedit("新")]);
        let fresh = fixture.frame(vec![commit("新")]);
        assert_eq!(vec![format!("新{value}")], changed_values(&fresh));
        assert!(fixture.frame(Vec::new()).is_empty());
    }
}

#[test]
fn public_root_binding_switch_rejects_continued_old_ime_update_and_commit() {
    let mut fixture = Fixture::new("before", (0, 0));
    fixture.frame(vec![preedit("旧かな")]);
    let next = presentation("document-b", "after", (0, 0));
    fixture
        .root
        .synchronize_with_lease(lease(2, next, fixture.events.clone()))
        .expect("switch");
    fixture.frame(Vec::new());

    let continued = fixture.frame(vec![preedit("旧かな続")]);
    assert!(changed_values(&continued).is_empty());
    assert!(fixture.frame(vec![preedit("")]).is_empty());
    assert!(fixture.frame(vec![preedit("旧かな再開")]).is_empty());
    let stale = fixture.frame(vec![commit("旧確定")]);
    assert!(changed_values(&stale).is_empty());
    assert_eq!(Some("after"), fixture.last_value.as_deref());
    let fresh_preedit = fixture.frame(vec![preedit("新かな")]);
    assert!(changed_values(&fresh_preedit).is_empty());
    let fresh = fixture.frame(vec![commit("新確定")]);
    assert_eq!(vec!["新確定after"], changed_values(&fresh));
    assert!(fixture.frame(Vec::new()).is_empty());
}

#[test]
fn public_root_disabled_binding_consumes_its_stale_ime_terminal_before_new_composition() {
    let mut fixture = Fixture::new("before", (0, 0));
    fixture.frame(vec![preedit("旧かな")]);
    let mut disabled = presentation("document-b", "after", (0, 0));
    disabled.text.disabled = true;
    disabled.text.focus_request = None;
    synchronize(&mut fixture, 2, disabled);
    assert!(fixture.frame(Vec::new()).is_empty());
    assert!(fixture.frame(vec![commit("旧確定")]).is_empty());

    synchronize(&mut fixture, 3, presentation("document-b", "after", (0, 0)));
    fixture.frame(Vec::new());
    let fresh_preedit = fixture.frame(vec![preedit("新かな")]);
    assert!(changed_values(&fresh_preedit).is_empty());
    assert_eq!(
        vec!["新確定after"],
        changed_values(&fixture.frame(vec![commit("新確定")]))
    );
}

#[test]
fn public_root_discarded_disabled_terminal_does_not_reapply_after_retry() {
    let mut fixture = Fixture::new("before", (0, 0));
    fixture.frame(vec![preedit("旧かな")]);
    synchronize_disabled_binding(&mut fixture);
    assert!(
        fixture
            .frame_with_discard(vec![commit("旧確定")])
            .is_empty()
    );

    synchronize(&mut fixture, 3, presentation("document-b", "after", (0, 0)));
    fixture.frame(Vec::new());
    assert!(changed_values(&fixture.frame(vec![preedit("新かな")])).is_empty());
    assert_eq!(
        vec!["新確定after"],
        changed_values(&fixture.frame(vec![commit("新確定")]))
    );
}

pub(super) fn synchronize_disabled_binding(fixture: &mut Fixture) {
    let mut disabled = presentation("document-b", "after", (0, 0));
    disabled.text.disabled = true;
    disabled.text.focus_request = None;
    synchronize(fixture, 2, disabled);
    fixture.frame(Vec::new());
}

pub(super) fn synchronize(
    fixture: &mut Fixture,
    revision: u64,
    presentation: EguiTextCommandSurfacePresentation,
) {
    fixture
        .root
        .synchronize_with_lease(lease(revision, presentation, fixture.events.clone()))
        .expect("synchronize");
}

pub(super) fn commit(text: &str) -> egui::Event {
    egui::Event::Ime(egui::ImeEvent::Commit(text.into()))
}

#[test]
fn public_root_consecutive_binding_switches_keep_old_commit_inert() {
    let mut fixture = Fixture::new("before", (0, 0));
    fixture.frame(vec![preedit("かな")]);
    for (revision, identity) in [(2, Some("b")), (3, None), (4, Some("c"))] {
        let mut next = presentation("temporary", "current", (0, 0));
        next.text_state_id = identity.map(UiStateId::new);
        next.text.focus_request = None;
        fixture
            .root
            .synchronize_with_lease(lease(revision, next, fixture.events.clone()))
            .expect("switch");
        fixture.frame(Vec::new());
    }
    let stale = fixture.frame(vec![commit("旧")]);
    assert!(changed_values(&stale).is_empty());
    assert_eq!(Some("current"), fixture.last_value.as_deref());
    fixture.frame(vec![preedit("新")]);
    assert_eq!(
        vec!["新current"],
        changed_values(&fixture.frame(vec![commit("新")]))
    );
}
