use super::*;

#[test]
fn physical_text_and_enter_submit_through_the_source_address_adapter() -> Result<(), String> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiSourceAddressStripAdapter::new("source-address-physical-submit")
        .map_err(|error| error.to_string())?;
    let mut source = SourceAddressStrip::new(SourceAddressPresentation::new(
        "ソースアドレス",
        "ソースアドレスを入力",
        "ソースアドレス入力",
    ));

    let _ = direct_frame_with_events(&context, &mut adapter, &mut source, Vec::new())?;
    let input_bounds = adapter
        .artifact_paint_plan()
        .and_then(|plan| {
            plan.operations.iter().find_map(|operation| {
                matches!(operation.kind, SourceAddressPaintOperationKind::Input(_))
                    .then_some(operation.clip_bounds)
            })
        })
        .ok_or_else(|| "source-address input must have a KUC-owned paint bound".to_owned())?;
    let input_point = egui::pos2(
        input_bounds.x as f32 + input_bounds.width as f32 / 2.0,
        input_bounds.y as f32 + input_bounds.height as f32 / 2.0,
    );
    let (_, focused) = direct_frame_with_events(
        &context,
        &mut adapter,
        &mut source,
        vec![
            egui::Event::PointerMoved(input_point),
            egui::Event::PointerButton {
                pos: input_point,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::default(),
            },
            egui::Event::PointerButton {
                pos: input_point,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::default(),
            },
        ],
    )?;
    assert!(
        focused
            .event_classes()
            .contains(&SourceAddressFrameEventClass::Focused),
        "input bounds: {input_bounds:?}"
    );
    assert!(
        !focused
            .event_classes()
            .contains(&SourceAddressFrameEventClass::Blurred)
    );
    let (_, typed) = direct_frame_with_events(
        &context,
        &mut adapter,
        &mut source,
        vec![egui::Event::Text("draft-one".to_owned())],
    )?;
    assert!(
        typed
            .event_classes()
            .contains(&SourceAddressFrameEventClass::DraftChanged)
    );
    let (_, submitted) = direct_frame_with_events(
        &context,
        &mut adapter,
        &mut source,
        vec![egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::default(),
        }],
    )?;
    assert!(
        submitted
            .event_classes()
            .contains(&SourceAddressFrameEventClass::Submitted)
    );
    let mut forwarder = Forwarder::default();
    submitted
        .forward_submissions_once(&mut forwarder)
        .unwrap_or_else(|never| match never {});
    assert_eq!(forwarder.0, ["draft-one"]);
    Ok(())
}
