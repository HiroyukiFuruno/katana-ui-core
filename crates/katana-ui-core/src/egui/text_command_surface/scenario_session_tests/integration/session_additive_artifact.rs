use super::*;

#[test]
fn text_change_forwarding_updates_the_next_session_projection() {
    let session = FullTextCommandSurfaceScenarioSession::new(
        FullTextCommandSurfaceScenarioId::ResizeScrollIme,
    );
    let scenario = FullTextCommandSurfaceScenarioFactory::new()
        .issue(FullTextCommandSurfaceScenarioId::ResizeScrollIme)
        .expect("scenario stages issue");
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(session.retain_lease().expect("initial session lease"))
        .expect("session root retains");
    let context = egui::Context::default();

    focus_session(
        &context,
        &mut root,
        &session,
        scenario.stages(),
        "current session lease",
    );

    let mut input = egui::RawInput::default();
    input
        .events
        .push(egui::Event::Text(String::from("session text ⭐️")));
    let _ = render_and_forward(
        &context,
        &mut root,
        session
            .synchronize_lease()
            .expect("session lease synchronizes"),
        input,
    );

    let updated = render_and_forward(
        &context,
        &mut root,
        session
            .synchronize_lease()
            .expect("updated session lease synchronizes"),
        egui::RawInput::default(),
    );
    assert!(
        updated
            .evidence_text
            .record
            .frame
            .layout_identity
            .contains("session text ⭐️"),
        "a forwarded text change must be retained by the next opaque projection"
    );
}

#[test]
fn additive_consumer_artifact_session_issues_and_renders_its_projection() {
    let session = FullTextCommandSurfaceScenarioSession::new_consumer_artifact();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(session.retain_lease().expect("consumer artifact lease"))
        .expect("consumer artifact root retains");
    let output = render_and_forward(
        &egui::Context::default(),
        &mut root,
        session
            .synchronize_lease()
            .expect("consumer artifact lease synchronizes"),
        egui::RawInput::default(),
    );

    assert!(!output.evidence_text.record.frame.layout_identity.is_empty());
}

#[test]
fn additive_consumer_artifact_session_retains_forwarded_text() {
    let session = FullTextCommandSurfaceScenarioSession::new_consumer_artifact();
    let scenario = FullTextCommandSurfaceScenarioFactory::new()
        .issue(FullTextCommandSurfaceScenarioId::ResizeScrollIme)
        .expect("focus stages issue");
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(session.retain_lease().expect("consumer artifact lease"))
        .expect("consumer artifact root retains");
    let context = egui::Context::default();

    focus_session(
        &context,
        &mut root,
        &session,
        scenario.stages(),
        "consumer artifact lease synchronizes",
    );

    let mut input = egui::RawInput::default();
    input.events.push(egui::Event::Text(String::from(
        "consumer artifact state ⭐️",
    )));
    let _ = render_and_forward(
        &context,
        &mut root,
        session
            .synchronize_lease()
            .expect("consumer artifact text lease synchronizes"),
        input,
    );

    let updated = render_and_forward(
        &context,
        &mut root,
        session
            .synchronize_lease()
            .expect("updated consumer artifact lease synchronizes"),
        egui::RawInput::default(),
    );
    assert!(
        updated
            .evidence_text
            .record
            .frame
            .layout_identity
            .contains("consumer artifact state ⭐️"),
        "a forwarded consumer-artifact text change must be retained by the next projection"
    );
}

#[test]
fn additive_consumer_artifact_factory_replays_the_full_stage_sequence() {
    let scenario = FullTextCommandSurfaceScenarioFactory::new()
        .issue_consumer_artifact()
        .expect("consumer artifact scenario remains issuable");
    let stages = scenario.stages().to_vec();
    assert_eq!(stages.len(), 10);

    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(scenario.into_lease().expect("consumer artifact lease"))
        .expect("consumer artifact root retains");
    let context = egui::Context::default();
    for stage in stages {
        let mut input = egui::RawInput::default();
        stage.apply_to(&mut input);
        let output = render_current_and_forward(&context, &mut root, input);
        assert!(!output.evidence_text.record.frame.layout_identity.is_empty());
    }
}
