use super::*;

#[test]
fn disclosure_supports_pointer_keyboard_accesskit_and_closes_outside() -> Result<(), String> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiDiagnosticsListAdapter::new("diagnostics-disclosure")
        .map_err(|error| error.to_string())?;
    let mut diagnostics = diagnostics();

    let (initial, _) = frame(&context, &mut adapter, &mut diagnostics, Vec::new())?;
    let disclosure = initial
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(id, node)| {
                (node.role() == egui::accesskit::Role::Button
                    && node.label().is_some_and(|label| label == "展開"))
                .then_some(*id)
            })
        })
        .ok_or_else(|| "visible disclosure AccessKit node".to_string())?;
    let (_, opened) = frame(
        &context,
        &mut adapter,
        &mut diagnostics,
        vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Click,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: disclosure,
                data: None,
            },
        )],
    )?;
    assert_eq!(
        opened,
        vec![DiagnosticsListEvent::DiagnosticFixPreviewToggled {
            id: katana_ui_core::molecule::DiagnosticId::new("error"),
            expanded: true,
        }]
    );
    let before_open = adapter
        .artifact_paint_plan()
        .ok_or_else(|| "closed plan".to_string())?
        .operations
        .len();
    let (opened_frame, _) = frame(&context, &mut adapter, &mut diagnostics, Vec::new())?;
    assert!(
        adapter
            .raster_evidence()
            .iter()
            .any(|evidence| evidence.text.contains("古い ⭐️"))
    );
    assert!(
        adapter
            .raster_evidence()
            .iter()
            .any(|evidence| evidence.text.contains("新しい ⭐️"))
    );
    assert!(
        adapter
            .artifact_paint_plan()
            .ok_or_else(|| "opened plan".to_string())?
            .operations
            .len()
            > before_open
    );
    assert!(
        opened_frame
            .platform_output
            .accesskit_update
            .as_ref()
            .is_some_and(|update| {
                update
                    .nodes
                    .iter()
                    .any(|(_, node)| node.label() == Some("折りたたむ"))
            })
    );

    let (_, closed_by_keyboard) = frame(
        &context,
        &mut adapter,
        &mut diagnostics,
        vec![egui::Event::Key {
            key: egui::Key::ArrowLeft,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
    )?;
    assert_eq!(
        closed_by_keyboard,
        vec![DiagnosticsListEvent::DiagnosticFixPreviewToggled {
            id: katana_ui_core::molecule::DiagnosticId::new("error"),
            expanded: false,
        }]
    );
    let (_, reopened) = frame(
        &context,
        &mut adapter,
        &mut diagnostics,
        vec![egui::Event::Key {
            key: egui::Key::ArrowRight,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
    )?;
    assert_eq!(
        reopened,
        vec![DiagnosticsListEvent::DiagnosticFixPreviewToggled {
            id: katana_ui_core::molecule::DiagnosticId::new("error"),
            expanded: true,
        }]
    );

    context.memory_mut(|memory| memory.request_focus(egui::Id::unique("outside-control")));
    let (_, ignored_escape) = frame(
        &context,
        &mut adapter,
        &mut diagnostics,
        vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
    )?;
    assert!(ignored_escape.is_empty());
    assert!(
        diagnostics
            .render_snapshot()
            .state
            .expanded_ids
            .contains(&katana_ui_core::molecule::DiagnosticId::new("error"))
    );

    let (_, closed_outside) = frame(
        &context,
        &mut adapter,
        &mut diagnostics,
        vec![egui::Event::PointerButton {
            pos: egui::pos2(880.0, 220.0),
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        }],
    )?;
    assert_eq!(
        closed_outside,
        vec![DiagnosticsListEvent::DiagnosticFixPreviewToggled {
            id: katana_ui_core::molecule::DiagnosticId::new("error"),
            expanded: false,
        }]
    );
    assert!(diagnostics.render_snapshot().state.expanded_ids.is_empty());
    assert!(!format!("{closed_outside:?}").contains("Key"));
    Ok(())
}
