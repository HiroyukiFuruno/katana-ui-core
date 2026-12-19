use super::*;

#[test]
fn core_open_state_renders_presentation_only_history_and_targetless_selection() -> Result<(), String>
{
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiSourceAddressStripAdapter::new("source-address-history-contract")
        .map_err(|error| error.to_string())?;
    let mut strip = strip();
    assert!(matches!(
        strip.apply_action(SourceAddressAction::OpenHistory),
        Some(SourceAddressEvent::HistoryOpened)
    ));

    let (output, _) = frame(&context, &mut adapter, &mut strip)?;
    let update = output
        .platform_output
        .accesskit_update
        .ok_or_else(|| "open history must remain accessible".to_owned())?;
    assert!(update.nodes.iter().any(|(_, node)| {
        node.role() == egui::accesskit::Role::Button && node.label() == Some("履歴項目")
    }));
    assert!(
        update
            .nodes
            .iter()
            .all(|(_, node)| node.label() != Some("opaque-history-target"))
    );

    assert!(matches!(
        strip.apply_action(SourceAddressAction::SelectHistory(0)),
        Some(SourceAddressEvent::HistorySelected)
    ));
    assert_eq!(strip.draft(), "履歴項目");
    Ok(())
}

#[test]
fn disabled_surface_has_no_mutating_submission_event() -> Result<(), String> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiSourceAddressStripAdapter::new("source-address-disabled-contract")
        .map_err(|error| error.to_string())?;
    let mut strip = strip();
    assert!(
        strip
            .apply_action(SourceAddressAction::SetEnabled(false))
            .is_some()
    );

    let (output, _) = frame(&context, &mut adapter, &mut strip)?;
    assert!(output.platform_output.accesskit_update.is_some());
    assert!(strip.apply_action(SourceAddressAction::Submit).is_none());
    assert!(!strip.focused());
    assert!(!strip.history_open());
    assert!(!strip.candidates_open());
    Ok(())
}

#[test]
fn accesskit_submit_forwards_a_one_shot_value_without_public_event_payload() -> Result<(), String> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiSourceAddressStripAdapter::new("source-address-submit-contract")
        .map_err(|error| error.to_string())?;
    let mut strip = strip();
    strip
        .apply_action(SourceAddressAction::SetDraft("日本語⭐️".to_owned()))
        .ok_or_else(|| "draft update was rejected".to_owned())?;

    let (initial, _) = frame(&context, &mut adapter, &mut strip)?;
    let submit = accesskit_button(&initial, "開く")?;
    let (_, receipt) = frame_with_events(
        &context,
        &mut adapter,
        &mut strip,
        vec![accesskit_click(submit)],
    )?;
    assert_eq!(
        receipt.event_classes(),
        &[SourceAddressFrameEventClass::Submitted]
    );

    let mut forwarder = Forwarder::default();
    receipt
        .forward_submissions_once(&mut forwarder)
        .unwrap_or_else(|never| match never {});
    assert_eq!(forwarder.0, ["日本語⭐️"]);
    Ok(())
}

#[test]
fn source_address_show_propagates_a_real_text_surface_raster_failure() -> Result<(), String> {
    let context = egui::Context::default();
    let mut adapter = EguiSourceAddressStripAdapter::new("source-address-text-error")
        .map_err(|error| error.to_string())?;
    let mut source = strip();
    let mut style = SourceAddressRenderStyle::default();
    style.input_raster.font.size = f32::NAN;
    let mut observed = None;

    let mut platform_output = context.run_ui(egui::RawInput::default(), |ui| {
        observed = Some(adapter.show_with_style(ui, &mut source, &style));
    });
    platform_output.textures_delta.clear();
    let error = observed
        .ok_or_else(|| "source-address render did not run".to_owned())?
        .err()
        .ok_or_else(|| "invalid text style should fail closed".to_owned())?;
    assert!(matches!(error, EguiSourceAddressStripError::TextSurface(_)));
    assert!(
        error
            .to_string()
            .contains("source-address text surface failed")
    );
    assert!(adapter.artifact_paint_plan().is_none());
    Ok(())
}

#[test]
fn same_frame_blank_edit_is_rejected_before_accesskit_submit() -> Result<(), String> {
    for replacement in ["", " \u{3000} "] {
        let context = egui::Context::default();
        context.enable_accesskit();
        let mut adapter = EguiSourceAddressStripAdapter::new("source-same-frame-blank")
            .map_err(|error| error.to_string())?;
        let mut source = strip().submission_policy(SourceAddressSubmissionPolicy::RequireNonBlank);
        source.apply_action(SourceAddressAction::SetDraft("previous".into()));
        frame(&context, &mut adapter, &mut source)?;
        let full = focus_source_field(&context, &mut adapter, &mut source)?;
        let submit = accesskit_button(&full, "開く")?;
        let mut events = vec![
            source_key(egui::Key::A, egui::Modifiers::COMMAND),
            source_key(egui::Key::Backspace, egui::Modifiers::NONE),
        ];
        if !replacement.is_empty() {
            events.push(egui::Event::Text(replacement.into()));
        }
        events.push(accesskit_click(submit));
        let (_, receipt) = frame_with_events(&context, &mut adapter, &mut source, events)?;
        assert_eq!(source.draft(), replacement);
        assert!(
            !receipt
                .event_classes()
                .contains(&SourceAddressFrameEventClass::Submitted)
        );
        let mut forwarder = Forwarder::default();
        receipt
            .forward_submissions_once(&mut forwarder)
            .unwrap_or_else(|never| match never {});
        assert!(forwarder.0.is_empty());
    }
    Ok(())
}
