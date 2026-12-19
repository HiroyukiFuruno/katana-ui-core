use super::*;

#[test]
fn removed_focused_scope_rejects_keyboard_navigation_without_a_replacement() -> Result<(), String> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiDiagnosticsListAdapter::new("removed-focused-scope")
        .map_err(|error| error.to_string())?;
    let mut diagnostics = scoped_diagnostics(2);
    let (initial, _) = frame(&context, &mut adapter, &mut diagnostics, Vec::new())?;
    let active_scope = initial
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update
                .nodes
                .iter()
                .find_map(|(id, node)| (node.label() == Some("現在の範囲")).then_some(*id))
        })
        .ok_or_else(|| "active scope AccessKit node".to_owned())?;
    let (_, selected) = frame(
        &context,
        &mut adapter,
        &mut diagnostics,
        vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Click,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: active_scope,
                data: None,
            },
        )],
    )?;
    assert!(matches!(
        selected.as_slice(),
        [DiagnosticsListEvent::ScopeSelected { scope_key }] if scope_key.as_str() == "active"
    ));

    diagnostics.set_scopes(Vec::<(String, String, String)>::new());
    let (_, rejected) = frame(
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

    assert!(rejected.is_empty());
    assert!(
        context.memory(|memory| memory.focused()).is_none(),
        "removing the focused scope must surrender its egui focus"
    );
    assert!(
        diagnostics
            .render_snapshot()
            .state
            .selected_scope_key
            .is_none()
    );

    diagnostics.set_scopes([
        (
            "all".to_owned(),
            "すべて".to_owned(),
            "すべての診断".to_owned(),
        ),
        (
            "active".to_owned(),
            "現在".to_owned(),
            "現在の範囲".to_owned(),
        ),
    ]);
    let (_, stale_focus_events) = frame(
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
        stale_focus_events.is_empty(),
        "reintroducing the scope must not restore stale keyboard focus"
    );
    Ok(())
}

pub(super) fn accesskit_click(target_node: egui::accesskit::NodeId) -> Vec<egui::Event> {
    vec![egui::Event::AccessKitActionRequest(
        egui::accesskit::ActionRequest {
            action: egui::accesskit::Action::Click,
            target_tree: egui::accesskit::TreeId::ROOT,
            target_node,
            data: None,
        },
    )]
}

pub(super) fn accesskit_node(
    output: &egui::FullOutput,
    label: &str,
) -> Result<egui::accesskit::NodeId, String> {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update
                .nodes
                .iter()
                .find_map(|(id, node)| (node.label() == Some(label)).then_some(*id))
        })
        .ok_or_else(|| format!("missing AccessKit node `{label}`"))
}

#[test]
fn disabled_parent_rejects_accesskit_scope_then_reenables_once() -> Result<(), String> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter =
        EguiDiagnosticsListAdapter::new("disabled-scope").map_err(|error| error.to_string())?;
    let mut diagnostics = scoped_diagnostics(2);
    let (initial, _) = frame(&context, &mut adapter, &mut diagnostics, Vec::new())?;
    let target = accesskit_node(&initial, "現在の範囲")?;
    assert_disabled_accesskit_request(&context, &mut adapter, &mut diagnostics, target)?;
    let (_, events) = frame(
        &context,
        &mut adapter,
        &mut diagnostics,
        accesskit_click(target),
    )?;
    assert!(
        matches!(events.as_slice(), [DiagnosticsListEvent::ScopeSelected { scope_key }] if scope_key.as_str() == "active")
    );
    Ok(())
}
