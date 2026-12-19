use super::*;

#[test]
fn physical_search_trace_routes_query_non_value_and_close_events() {
    let session =
        FullTextCommandSurfaceScenarioSession::new(FullTextCommandSurfaceScenarioId::Find);
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(session.retain_lease().expect("initial session lease"))
        .expect("session root retains");
    let context = egui::Context::default();
    let initial = render_and_forward(
        &context,
        &mut root,
        session.synchronize_lease().expect("initial frame lease"),
        egui::RawInput::default(),
    );
    let toggled = toggle_match_case(&context, &mut root, &session, &initial);
    assert_eq!(
        session
            .state
            .borrow()
            .search_options
            .map(|options| options.match_case),
        Some(true)
    );

    drive_search_trace(&context, &mut root, &session, &toggled);

    assert!(
        session
            .state
            .borrow()
            .search_query
            .as_deref()
            .is_some_and(|query| query.contains("入力 ⭐️"))
    );
    assert!(
        session.state.borrow().search_visible == Some(false),
        "the close receipt must update the next session projection"
    );
    assert!(
        session.state.borrow().result_position.is_none(),
        "navigation receipts must not invent a result position"
    );

    assert_reopened_search(&context, &mut root, &session);
}

#[test]
fn physical_replace_input_is_extracted_from_the_actual_root_context() {
    let mut root = replace_input_root();
    let context = egui::Context::default();
    let initial = render_current(&context, &mut root, egui::RawInput::default());
    let pointer = replace_input_point(&initial);
    let _ = render_current(
        &context,
        &mut root,
        egui::RawInput {
            events: vec![
                egui::Event::PointerMoved(pointer),
                search_primary_pointer(pointer, true),
            ],
            ..egui::RawInput::default()
        },
    );
    let _ = render_current(
        &context,
        &mut root,
        egui::RawInput {
            events: vec![search_primary_pointer(pointer, false)],
            ..egui::RawInput::default()
        },
    );
    let changed = render_current(
        &context,
        &mut root,
        egui::RawInput {
            events: vec![egui::Event::Text(String::from("replacement ⭐️"))],
            ..egui::RawInput::default()
        },
    );
    let update = ScenarioSessionUpdate::from_context(&changed.events().current_context());

    assert!(
        update
            .replace_value
            .as_deref()
            .is_some_and(|value| value.contains("replacement ⭐️"))
    );
}

pub(super) fn drive_search_trace(
    context: &egui::Context,
    root: &mut crate::egui::text_command_surface::EguiTextCommandSurfaceHostRoot,
    session: &FullTextCommandSurfaceScenarioSession,
    toggled: &crate::egui::text_command_surface::EguiTextCommandSurfaceRootOutput,
) {
    let mut continuation = toggled
        .interaction_locator()
        .begin_search_trace()
        .expect("search continuation");

    for _ in 0..SEARCH_TRACE_STEP_LIMIT {
        let mut input = egui::RawInput::default();
        continuation
            .apply_to_raw_input_once(&mut input)
            .expect("search step applies");
        let output = render_and_forward(
            context,
            root,
            session.synchronize_lease().expect("search frame lease"),
            input,
        );
        match continuation
            .advance(output.interaction_locator())
            .expect("search step advances")
        {
            Some(next) => continuation = next,
            None => break,
        }
    }
}

pub(super) fn assert_reopened_search(
    context: &egui::Context,
    root: &mut crate::egui::text_command_surface::EguiTextCommandSurfaceHostRoot,
    session: &FullTextCommandSurfaceScenarioSession,
) {
    session.reopen_search();
    let reopened = render_and_forward(
        context,
        root,
        session.synchronize_lease().expect("reopened session lease"),
        egui::RawInput::default(),
    );
    assert!(
        reopened.search_record.is_some(),
        "explicit reopen restores search"
    );
    assert!(
        reopened
            .search_record
            .as_ref()
            .expect("reopened search record")
            .controls
            .iter()
            .any(|control| control.control_id.ends_with(":match-case") && control.active)
    );
    assert!(
        !reopened.accesskit_text_input_nodes.is_empty(),
        "the reopened frame retains current AccessKit evidence"
    );
    assert!(
        reopened.evidence_composite.non_transparent_pixel_count > 0,
        "the reopened frame retains KUC-owned frame evidence"
    );
}
