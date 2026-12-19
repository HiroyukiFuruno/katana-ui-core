#[test]
fn physical_ime_commit_updates_only_the_next_kuc_scenario_projection() {
    let session = FullTextCommandSurfaceScenarioSession::new(
        FullTextCommandSurfaceScenarioId::ResizeScrollIme,
    );
    let stages = ime_scenario_stages();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(session.retain_lease().expect("initial session lease"))
        .expect("session root retains");
    let context = egui::Context::default();

    for stage in stages.iter().skip(1) {
        let mut input = egui::RawInput::default();
        stage.apply_to(&mut input);
        let _ = render_and_forward(
            &context,
            &mut root,
            session.synchronize_lease().expect("current session lease"),
            input,
        );
    }

    let updated = render_and_forward(
        &context,
        &mut root,
        session.synchronize_lease().expect("updated session lease"),
        egui::RawInput::default(),
    );
    assert!(
        updated
            .evidence_text
            .record
            .frame
            .layout_identity
            .contains("入力"),
        "the KUC-owned next frame retains the physical IME commit"
    );
    assert!(
        updated
            .evidence_text
            .record
            .frame
            .layout_identity
            .contains("⭐️"),
        "the session preserves the existing VS16 fixture while accepting IME input"
    );
    assert!(
        updated.evidence_composite.non_transparent_pixel_count > 0,
        "the updated value remains part of the KUC-owned composite"
    );
}

#[test]
fn search_projection_preserves_visible_state_and_only_kuc_owned_values() {
    use crate::molecule::structured::{ReplaceMode, SearchOptionKind};

    let text = String::from("original ⭐️");
    let mut state = ScenarioSessionState::default();
    state.apply(
        ScenarioSessionUpdate {
            search_visible: Some(false),
            search_query: Some(String::from("needle")),
            search_option_changes: vec![
                (SearchOptionKind::MatchCase, true),
                (SearchOptionKind::UseRegex, true),
            ],
            replace_mode: Some(ReplaceMode::Visible),
            replace_value: Some(String::from("replacement")),
            result_position: Some((4, Some(2))),
            ..ScenarioSessionUpdate::default()
        },
        &text,
    );

    assert!(
        state
            .presentation(super::FullTextCommandSurfaceScenarioId::Find)
            .search
            .is_none()
    );

    state.apply(
        ScenarioSessionUpdate {
            search_visible: Some(true),
            ..ScenarioSessionUpdate::default()
        },
        &text,
    );
    let search = state
        .presentation(super::FullTextCommandSurfaceScenarioId::Find)
        .search
        .expect("explicit reopen projects search");
    assert_eq!(search.value.query, "needle");
    assert!(search.value.options.match_case);
    assert!(search.value.options.use_regex);
    assert_eq!(search.value.replace_mode, ReplaceMode::Visible);
    assert_eq!(search.value.replace_value, "replacement");
    assert_eq!(search.value.result_count, Some(4));
    assert_eq!(search.value.active_index, Some(2));
    assert_eq!(
        state.text, None,
        "search state must not invent a document change"
    );
}

mod search_events;

fn ime_scenario_stages()
-> Vec<crate::egui::text_command_surface::FullTextCommandSurfaceRawInputStage> {
    let scenario = FullTextCommandSurfaceScenarioFactory::new()
        .issue(FullTextCommandSurfaceScenarioId::ResizeScrollIme)
        .expect("scenario stages issue");
    scenario.stages().to_vec()
}

#[path = "state/text_not_selection.rs"]
mod text_not_selection;
