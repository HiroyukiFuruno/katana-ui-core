use super::*;

#[test]
fn search_artifact_plan_owns_input_and_control_paint_with_raw_input_contracts() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiCommandChromeAdapter::default();
    let mut strip = strip(SearchControlCapabilities::all_available());

    let (first_frame, first) = run_frame(&context, &mut adapter, &mut strip, Vec::new());
    let first = expect_output(first);
    assert_eq!(first.record, first.artifact.record);
    assert_eq!(first.events, first.artifact.events);
    assert_eq!(first.text_events, first.artifact.text_events);
    assert_eq!(64, first.artifact.frame_record_hash.len());
    assert_eq!(64, first.artifact.paint_plan_hash.len());
    assert!(plan_has_fill(
        &first,
        EguiCommandChromeDrawLayer::PanelFill,
        first.record.query.frame.surface_bounds,
        [24, 24, 24, 255],
    ));
    for control in &first.record.controls {
        assert!(
            first
                .artifact
                .paint_plan
                .operations
                .iter()
                .any(|operation| {
                    matches!(
                        &operation.kind,
                        CommandChromePaintOperationKind::Texture { texture, .. }
                            if texture.identity == control.raster_identity
                    )
                })
        );
    }
    let Some(update) = first_frame.platform_output.accesskit_update else {
        panic!("the enabled egui context did not emit an AccessKit tree update");
    };
    assert!(update.nodes.iter().any(|(_, node)| {
        node.role() == egui::accesskit::Role::TextInput && node.label() == Some("検索語 ⭐️")
    }));

    let match_case = control_point(&first, ":match-case");
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut strip,
        vec![pointer_button(match_case, true)],
    );
    let (_, match_case_released) = run_frame(
        &context,
        &mut adapter,
        &mut strip,
        vec![pointer_button(match_case, false)],
    );
    let match_case_released = expect_output(match_case_released);
    assert!(
        match_case_released
            .events
            .contains(&CommandChromeSearchEvent::Strip {
                event: SearchControlStripEvent::SearchOptionChanged {
                    option: SearchOptionKind::MatchCase,
                    enabled: true,
                },
            })
    );
    let (_, active) = run_frame(&context, &mut adapter, &mut strip, Vec::new());
    let active = expect_output(active);
    let active_control = active
        .record
        .controls
        .iter()
        .find(|control| control.control_id.ends_with(":match-case"))
        .expect("the match-case control did not render");
    assert!(active_control.active);
    assert!(plan_has_fill(
        &active,
        EguiCommandChromeDrawLayer::ActionFill,
        active_control.bounds,
        [64, 96, 160, 255],
    ));

    let replace_point = center(
        active
            .record
            .replace
            .as_ref()
            .expect("the replacement input did not render")
            .frame
            .content_bounds,
    );
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut strip,
        vec![pointer_button(replace_point, true)],
    );
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut strip,
        vec![pointer_button(replace_point, false)],
    );
    let (_, replacement_typed) = run_frame(
        &context,
        &mut adapter,
        &mut strip,
        vec![egui::Event::Text("置換語 ⭐️".to_string())],
    );
    let replacement_typed = expect_output(replacement_typed);
    assert!(
        replacement_typed
            .events
            .contains(&CommandChromeSearchEvent::Strip {
                event: SearchControlStripEvent::ReplaceValueChanged("置換語 ⭐️".to_string()),
            })
    );
    assert!(replacement_typed.text_events.iter().any(|event| {
        matches!(
            event,
            katana_ui_core::text_surface::TextSurfaceEvent::TextArea(
                katana_ui_core::atom::TextAreaEvent::Change(value)
            ) if value == "置換語 ⭐️"
        )
    }));

    for (suffix, scope) in [
        (":replace-one", SearchReplaceScope::One),
        (":replace-all", SearchReplaceScope::All),
    ] {
        let point = control_point(&replacement_typed, suffix);
        let _ = run_frame(
            &context,
            &mut adapter,
            &mut strip,
            vec![pointer_button(point, true)],
        );
        let (_, replaced) = run_frame(
            &context,
            &mut adapter,
            &mut strip,
            vec![pointer_button(point, false)],
        );
        assert!(
            expect_output(replaced)
                .events
                .contains(&CommandChromeSearchEvent::Strip {
                    event: SearchControlStripEvent::ReplaceRequested {
                        scope,
                        value: "置換語 ⭐️".to_string(),
                    },
                })
        );
    }

    let close = control_point(&replacement_typed, ":close");
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut strip,
        vec![pointer_button(close, true)],
    );
    let (_, closed) = run_frame(
        &context,
        &mut adapter,
        &mut strip,
        vec![pointer_button(close, false)],
    );
    assert!(
        expect_output(closed)
            .events
            .contains(&CommandChromeSearchEvent::CloseRequested)
    );
}
