use super::*;

#[test]
fn actual_egui_surface_publishes_generic_japanese_accesskit_labels() -> Result<(), String> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiSourceAddressStripAdapter::new("source-address-contract")
        .map_err(|error| error.to_string())?;
    let mut strip = strip();

    let (output, _) = frame(&context, &mut adapter, &mut strip)?;
    let update = output
        .platform_output
        .accesskit_update
        .ok_or_else(|| "enabled egui context must publish AccessKit".to_owned())?;

    assert!(update.nodes.iter().any(|(_, node)| {
        node.role() == egui::accesskit::Role::TextInput
            && node.label() == Some("ソースアドレス入力")
    }));
    assert!(update.nodes.iter().any(|(_, node)| {
        node.role() == egui::accesskit::Role::Button && node.label() == Some("履歴を開く")
    }));
    assert!(update.nodes.iter().any(|(_, node)| {
        node.role() == egui::accesskit::Role::Button && node.label() == Some("候補を開く")
    }));
    let serialized = format!("{update:?}");
    assert!(!serialized.contains("opaque-history-target"));
    assert!(!serialized.contains("opaque-candidate-target"));
    Ok(())
}

#[test]
fn actual_egui_disabled_strip_disallows_accesskit_activation() -> Result<(), String> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiSourceAddressStripAdapter::new("source-address-disabled-toggle")
        .map_err(|error| error.to_string())?;
    let mut strip = strip();
    assert!(
        strip
            .apply_action(SourceAddressAction::SetEnabled(false))
            .is_some()
    );

    let (initial, _) = frame(&context, &mut adapter, &mut strip)?;
    let history = accesskit_button(&initial, "履歴を開く")?;
    let submit = accesskit_button(&initial, "開く")?;
    let candidate = accesskit_button(&initial, "候補を開く")?;

    let (_, history_receipt) = frame_with_events(
        &context,
        &mut adapter,
        &mut strip,
        vec![accesskit_click(history)],
    )?;
    let (_, submit_receipt) = frame_with_events(
        &context,
        &mut adapter,
        &mut strip,
        vec![accesskit_click(submit)],
    )?;
    let (_, candidate_receipt) = frame_with_events(
        &context,
        &mut adapter,
        &mut strip,
        vec![accesskit_click(candidate)],
    )?;

    assert!(!strip.history_open());
    assert!(!strip.candidates_open());
    assert!(history_receipt.event_classes().is_empty());
    assert!(submit_receipt.event_classes().is_empty());
    assert!(candidate_receipt.event_classes().is_empty());
    let mut forwarder = Forwarder::default();
    history_receipt
        .forward_submissions_once(&mut forwarder)
        .unwrap_or_else(|never| match never {});
    submit_receipt
        .forward_submissions_once(&mut forwarder)
        .unwrap_or_else(|never| match never {});
    candidate_receipt
        .forward_submissions_once(&mut forwarder)
        .unwrap_or_else(|never| match never {});
    assert!(forwarder.0.is_empty());
    Ok(())
}

#[test]
fn actual_egui_selects_history_and_candidate_entries_via_accesskit() -> Result<(), String> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiSourceAddressStripAdapter::new("source-address-entry-selection")
        .map_err(|error| error.to_string())?;
    let mut source = strip();

    let (initial, _) = frame(&context, &mut adapter, &mut source)?;
    let history_toggle = accesskit_button(&initial, "履歴を開く")?;
    let (_, opened_history) = frame_with_events(
        &context,
        &mut adapter,
        &mut source,
        vec![accesskit_click(history_toggle)],
    )?;
    assert!(
        opened_history
            .event_classes()
            .contains(&SourceAddressFrameEventClass::HistoryOpened)
    );

    let (history_frame, _) = frame(&context, &mut adapter, &mut source)?;
    let history_entry = accesskit_button(&history_frame, "履歴項目")?;
    let (_, selected_history) = frame_with_events(
        &context,
        &mut adapter,
        &mut source,
        vec![accesskit_click(history_entry)],
    )?;
    assert_eq!(source.draft(), "履歴項目");
    assert!(
        selected_history
            .event_classes()
            .contains(&SourceAddressFrameEventClass::HistorySelected)
    );

    let (closed_history, _) = frame(&context, &mut adapter, &mut source)?;
    let candidates_toggle = accesskit_button(&closed_history, "候補を開く")?;
    let (_, opened_candidates) = frame_with_events(
        &context,
        &mut adapter,
        &mut source,
        vec![accesskit_click(candidates_toggle)],
    )?;
    assert!(
        opened_candidates
            .event_classes()
            .contains(&SourceAddressFrameEventClass::CandidatesOpened)
    );

    let (candidate_frame, _) = frame(&context, &mut adapter, &mut source)?;
    let candidate_entry = accesskit_button(&candidate_frame, "候補項目")?;
    let (_, selected_candidate) = frame_with_events(
        &context,
        &mut adapter,
        &mut source,
        vec![accesskit_click(candidate_entry)],
    )?;
    assert_eq!(source.draft(), "候補項目");
    assert!(
        selected_candidate
            .event_classes()
            .contains(&SourceAddressFrameEventClass::CandidateSelected)
    );
    Ok(())
}
