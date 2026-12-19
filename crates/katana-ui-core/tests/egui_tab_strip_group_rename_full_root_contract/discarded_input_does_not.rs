use super::*;

#[test]
fn discarded_input_does_not_cross_same_path_target_or_correlation_lease() {
    struct CorrelatedPort {
        inner: RecordingPort,
        deliveries: RenameDeliveries,
    }
    impl TabStripProposalPort for CorrelatedPort {
        fn inline_rename_started(
            &mut self,
            receipt: katana_ui_core::egui::text_command_surface::TabStripInlineRenameStarted,
        ) -> Result<(), TabStripProposalPortError> {
            self.inner.inline_rename_started(receipt)
        }
        fn forward_proposal(
            &mut self,
            proposal: TabStripProposal,
        ) -> Result<(), TabStripProposalPortError> {
            let correlation = proposal.correlation().clone();
            if let TabStripProposalOperation::RenameGroup { group, name } =
                proposal.into_operation()
            {
                let value = name.as_str().to_owned();
                self.inner.names.lock().unwrap().push(value.clone());
                self.deliveries
                    .lock()
                    .unwrap()
                    .push((group, correlation, value));
            }
            Ok(())
        }
    }
    let deliveries = Arc::new(Mutex::new(Vec::new()));
    let starts = Arc::new(Mutex::new(Vec::new()));
    let names = Arc::new(Mutex::new(Vec::new()));
    let port = CorrelatedPort {
        inner: RecordingPort {
            starts: Arc::clone(&starts),
            names: Arc::clone(&names),
        },
        deliveries: Arc::clone(&deliveries),
    };
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(
            katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(
                token(1),
                |_| Ok(None),
            )
            .with_tab_strip(TabStripProjectionLease::new(projection(1, true)).with_proposal_port(port)),
        )
        .unwrap();
    let context = egui::Context::default();
    frame(&context, &mut root, Vec::new());
    frame(&context, &mut root, Vec::new());
    frame(&context, &mut root, Vec::new());
    {
        let started = starts.lock().unwrap();
        assert_eq!(started.len(), 1, "old editor was actually started");
        assert_eq!(
            started[0].0,
            TabStripGroupTarget::from_opaque_bytes(b"rename-group")
        );
        assert_eq!(
            started[0].1,
            TabStripCorrelation::from_opaque_bytes(b"rename-correlation")
        );
    }
    frame_discard_with_events(
        &context,
        &mut root,
        vec![egui::Event::Ime(egui::ImeEvent::Commit(
            "破棄される名前".to_owned(),
        ))],
    );
    root.synchronize_with_lease(
        katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(
            token(2),
            |_| Ok(None),
        )
        .with_tab_strip(
            TabStripProjectionLease::new(
                TabStripProjection::new(
                    2,
                    TabStripCorrelation::from_opaque_bytes(b"replacement-correlation"),
                )
                .group(
                    TabStripGroupDescriptor::new(
                        TabStripGroupTarget::from_opaque_bytes(b"replacement-group"),
                        TabStripText::new("Replacement"),
                    )
                    .capabilities(TabStripGroupCapabilities::new().renamable(true))
                    .popup(
                        TabStripGroupPopupPresentation::new()
                            .rename_placeholder(TabStripText::new("Replacement name"))
                            .request_inline_rename(true)
                            .rename_policy(TabStripRenamePolicy::OnChange),
                    ),
                ),
            )
            .with_proposal_port(CorrelatedPort {
                inner: RecordingPort {
                    starts: Arc::clone(&starts),
                    names: Arc::clone(&names),
                },
                deliveries: Arc::clone(&deliveries),
            }),
        ),
    )
    .unwrap();
    frame(&context, &mut root, Vec::new());
    frame(&context, &mut root, Vec::new());
    let replacement = frame(&context, &mut root, Vec::new());
    assert!(
        replacement
            .platform_output
            .accesskit_update
            .as_ref()
            .unwrap()
            .nodes
            .iter()
            .any(|(_, node)| node.label() == Some("Replacement name")
                && node.value() == Some("Replacement"))
    );
    assert!(deliveries.lock().unwrap().is_empty());
    assert!(
        names.lock().unwrap().is_empty(),
        "discarded name is not forwarded"
    );
    let started = starts.lock().unwrap();
    assert_eq!(started.len(), 2);
    assert_eq!(
        started[1].0,
        TabStripGroupTarget::from_opaque_bytes(b"replacement-group")
    );
    assert_eq!(
        started[1].1,
        TabStripCorrelation::from_opaque_bytes(b"replacement-correlation")
    );
    drop(started);
    frame(
        &context,
        &mut root,
        vec![egui::Event::Ime(egui::ImeEvent::Commit(
            "新しい名前".to_owned(),
        ))],
    );
    frame(&context, &mut root, Vec::new());
    assert_eq!(names.lock().unwrap().as_slice(), ["Replacement新しい名前"]);
    assert_eq!(
        deliveries.lock().unwrap().as_slice(),
        &[(
            TabStripGroupTarget::from_opaque_bytes(b"replacement-group"),
            TabStripCorrelation::from_opaque_bytes(b"replacement-correlation"),
            "Replacement新しい名前".to_owned(),
        )]
    );
}
