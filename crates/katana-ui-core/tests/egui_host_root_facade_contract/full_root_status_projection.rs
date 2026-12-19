use super::*;

#[test]
fn full_root_status_projection_retains_accessibility_hash_across_update_and_narrow_width() {
    let status_presentation = || {
        let text = TextSurface::new(TextSurfaceProps::new(
            katana_ui_core::atom::TextArea::new("status-root-text").value("日本語 status"),
            Vec::<UiTextSpan>::new(),
            TextSurfaceViewport::new(0, 0, 640, 360),
        ));
        EguiTextCommandSurfacePresentation {
            text_state_id: Some(UiStateId::new("status-root-text")),
            text: TextSurfacePresentation::from_props(text.props()),
            toolbar: None,
            floating: None,
            search: None,
            context_menu: None,
        }
    };
    let status = || {
        StatusBar::new("status")
            .mode(StatusBarMode::MultiSegment)
            .segment(
                StatusBarSegment::new("ready", "Ready")
                    .alignment(StatusBarSegmentAlignment::Leading)
                    .accessibility_label("Status: Ready"),
            )
            .segment(
                StatusBarSegment::new("changes", "Unsaved changes")
                    .alignment(StatusBarSegmentAlignment::Trailing)
                    .accessibility_label("Status: Unsaved changes"),
            )
    };
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        1,
        b"status-full-root".to_vec(),
        status_presentation(),
        TextCommandSurfaceStyle::standard().expect("standard style"),
    )
    .expect("status token");
    let lease = EguiTextCommandSurfaceHostProjectionLease::new(
        token,
        |_context: KucRootEventBatchContext| Ok(None),
    )
    .with_status_diagnostics(StatusDiagnosticsProjectionLease::new().with_status_bar(status()));
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease)
        .expect("status root");
    let context = egui::Context::default();
    context.enable_accesskit();
    let (first, first_output) = host_frame_with_output(&context, &mut root, Vec::new(), 800.0);
    assert!(!first.record().accessibility_snapshot_hash().is_empty());
    let update = first_output
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("status AccessKit update");
    for label in ["Status: Ready", "Status: Unsaved changes"] {
        let node = update
            .nodes
            .iter()
            .find_map(|(_, node)| (node.label() == Some(label)).then_some(node))
            .unwrap_or_else(|| panic!("missing status label {label}"));
        assert_eq!(node.role(), egui::accesskit::Role::Label);
        assert!(
            node.bounds()
                .is_some_and(|bounds| bounds.x1 > bounds.x0 && bounds.y1 > bounds.y0)
        );
        assert!(!node.supports_action(egui::accesskit::Action::Click));
    }
    let updated = EguiTextCommandSurfaceHostProjectionEncoder::token(
        2,
        b"status-full-root".to_vec(),
        status_presentation(),
        TextCommandSurfaceStyle::standard().expect("standard style"),
    )
    .expect("status update token");
    let update_lease = EguiTextCommandSurfaceHostProjectionLease::new(
        updated,
        |_context: KucRootEventBatchContext| Ok(None),
    )
    .with_status_diagnostics(
        StatusDiagnosticsProjectionLease::new().with_status_bar(
            StatusBar::new("status")
                .mode(StatusBarMode::MultiSegment)
                .segment(
                    StatusBarSegment::new("ready", "A very long updated status message")
                        .accessibility_label("Status: Updated"),
                ),
        ),
    );
    root.synchronize_with_lease(update_lease)
        .expect("status update");
    let (second, second_output) = host_frame_with_output(&context, &mut root, Vec::new(), 96.0);
    assert!(!second.record().accessibility_snapshot_hash().is_empty());
    assert_ne!(
        first.record().accessibility_snapshot_hash(),
        second.record().accessibility_snapshot_hash()
    );
    let update = second_output
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("narrow status AccessKit update");
    let updated = update
        .nodes
        .iter()
        .find_map(|(_, node)| (node.label() == Some("Status: Updated")).then_some(node))
        .expect("updated status label");
    assert!(
        updated
            .bounds()
            .is_some_and(|bounds| bounds.x1 > bounds.x0 && bounds.y1 > bounds.y0)
    );
    let cleared = EguiTextCommandSurfaceHostProjectionEncoder::token(
        3,
        b"status-full-root".to_vec(),
        status_presentation(),
        TextCommandSurfaceStyle::standard().expect("standard style"),
    )
    .expect("status clear token");
    root.synchronize_with_lease(
        EguiTextCommandSurfaceHostProjectionLease::new(
            cleared,
            |_context: KucRootEventBatchContext| Ok(None),
        )
        .with_status_diagnostics(
            StatusDiagnosticsProjectionLease::new()
                .with_status_bar(StatusBar::new("status").mode(StatusBarMode::MultiSegment)),
        ),
    )
    .expect("status clear");
    let (_, cleared_output) = host_frame_with_output(&context, &mut root, Vec::new(), 96.0);
    if let Some(update) = cleared_output.platform_output.accesskit_update.as_ref() {
        assert!(
            !update
                .nodes
                .iter()
                .any(|(_, node)| node.label() == Some("Status: Updated"))
        );
    }
}
