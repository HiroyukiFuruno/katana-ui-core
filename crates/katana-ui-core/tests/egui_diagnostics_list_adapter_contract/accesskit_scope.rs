use super::*;

#[test]
fn scope_pointer_keyboard_and_stale_accesskit_use_current_resolver() -> Result<(), String> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter =
        EguiDiagnosticsListAdapter::new("scope-events").map_err(|error| error.to_string())?;
    let mut diagnostics = scoped_diagnostics(2);
    let (initial, _) = frame(&context, &mut adapter, &mut diagnostics, Vec::new())?;
    let second = initial
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update
                .nodes
                .iter()
                .find_map(|(id, node)| (node.label() == Some("現在の範囲")).then_some(*id))
        })
        .ok_or_else(|| "second scope AccessKit node".to_string())?;
    let (_, selected) = frame(
        &context,
        &mut adapter,
        &mut diagnostics,
        vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Click,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: second,
                data: None,
            },
        )],
    )?;
    assert!(
        matches!(selected.as_slice(), [DiagnosticsListEvent::ScopeSelected { scope_key }] if scope_key.as_str() == "active")
    );
    assert_eq!(1, diagnostics.render_snapshot().visible.total_count);

    let (_, keyboard) = frame(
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
    assert!(
        matches!(keyboard.as_slice(), [DiagnosticsListEvent::ScopeSelected { scope_key }] if scope_key.as_str() == "all")
    );

    let (_, keyboard) = frame(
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
    assert!(
        matches!(keyboard.as_slice(), [DiagnosticsListEvent::ScopeSelected { scope_key }] if scope_key.as_str() == "active")
    );

    let (stale_frame, _) = frame(&context, &mut adapter, &mut diagnostics, Vec::new())?;
    let old_second = stale_frame
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update
                .nodes
                .iter()
                .find_map(|(id, node)| (node.label() == Some("現在の範囲")).then_some(*id))
        })
        .ok_or_else(|| "scope node before removal".to_string())?;
    diagnostics.set_scopes(vec![(
        "all".into(),
        "すべて ⭐️".into(),
        "すべての診断 ⭐️".into(),
    )]);
    let (_, stale) = frame(
        &context,
        &mut adapter,
        &mut diagnostics,
        vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Click,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: old_second,
                data: None,
            },
        )],
    )?;
    assert!(stale.is_empty());
    Ok(())
}

#[test]
fn one_scope_is_visible_but_disabled_for_accesskit_activation() -> Result<(), String> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter =
        EguiDiagnosticsListAdapter::new("scope-disabled").map_err(|error| error.to_string())?;
    let mut diagnostics = scoped_diagnostics(1);
    let (initial, _) = frame(&context, &mut adapter, &mut diagnostics, Vec::new())?;
    let target = initial
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update
                .nodes
                .iter()
                .find_map(|(id, node)| (node.label() == Some("すべての診断 ⭐️")).then_some(*id))
        })
        .ok_or_else(|| "disabled scope AccessKit node".to_string())?;
    let node = initial
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or_else(|| "AccessKit update missing".to_string())?
        .nodes
        .iter()
        .find_map(|(id, node)| (*id == target).then_some(node))
        .ok_or_else(|| "disabled scope node missing".to_string())?;
    assert!(!node.supports_action(egui::accesskit::Action::Click));
    let (_, events) = frame(
        &context,
        &mut adapter,
        &mut diagnostics,
        vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Click,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: target,
                data: None,
            },
        )],
    )?;
    assert!(events.is_empty());
    Ok(())
}
