use super::*;

#[test]
fn public_root_expired_selectable_target_ignores_old_ax_click() {
    let tab = TabStripTabTarget::from_opaque_bytes(b"expired-tab");
    let correlation = TabStripCorrelation::from_opaque_bytes(b"expired-correlation");
    let host = Arc::new(Mutex::new(tab_host_effects::HostState {
        tab_order: vec![tab.clone()],
        ..Default::default()
    }));
    let mut root = root_with_host(
        tab_host_effects::projection_with_selectable(1, correlation.clone(), tab, true),
        Arc::clone(&host),
    );
    let context = egui::Context::default();
    context.enable_accesskit();
    let initial = frame(&context, &mut root, Vec::new());
    let old_id = ax_button_id(&initial, "失効対象");
    root.synchronize_with_lease(lease_for(
        2,
        tab_host_effects::projection_with_selectable(
            2,
            correlation,
            TabStripTabTarget::from_opaque_bytes(b"expired-tab"),
            false,
        ),
        HostPort(Arc::clone(&host)),
    ))
    .unwrap();
    let expired = frame(&context, &mut root, Vec::new());
    let node = expired
        .platform_output
        .accesskit_update
        .as_ref()
        .unwrap()
        .nodes
        .iter()
        .find(|(_, node)| {
            node.role() == egui::accesskit::Role::Label && node.label() == Some("失効対象")
        })
        .map(|(_, node)| node)
        .expect("passive label");
    assert!(!node.supports_action(egui::accesskit::Action::Click));
    frame(&context, &mut root, ax_activate(old_id));
    let state = host.lock().unwrap();
    assert!(state.selected.is_none());
    assert_eq!(
        state.tab_order,
        vec![TabStripTabTarget::from_opaque_bytes(b"expired-tab")]
    );
    assert_eq!(state.operations, 0);
}

impl TabStripProposalPort for CorrelatingPort {
    fn forward_proposal(
        &mut self,
        proposal: TabStripProposal,
    ) -> Result<(), TabStripProposalPortError> {
        if proposal.correlation() != *self.accepted.lock().unwrap() {
            self.rejections
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            return Err(TabStripProposalPortError::Rejected);
        }
        let mut port = HostPort(Arc::clone(&self.state));
        port.forward_proposal(proposal)
    }
}

impl TabStripProposalPort for RejectOncePort {
    fn forward_proposal(
        &mut self,
        proposal: TabStripProposal,
    ) -> Result<(), TabStripProposalPortError> {
        if self
            .reject_next
            .swap(false, std::sync::atomic::Ordering::AcqRel)
        {
            return Err(TabStripProposalPortError::Rejected);
        }
        self.router_markers
            .lock()
            .unwrap()
            .push(proposal.correlation());
        let mut port = HostPort(Arc::clone(&self.state));
        port.forward_proposal(proposal)
    }
}

pub(super) fn lease_with_body(
    revision: u64,
    body: &str,
    projection: TabStripProjection,
    port: RejectOncePort,
    root_router: Arc<Mutex<String>>,
    router_marker: &str,
) -> EguiTextCommandSurfaceHostProjectionLease {
    let router_marker = router_marker.to_owned();
    EguiTextCommandSurfaceHostProjectionLease::new(
        token_with_body(revision, body),
        move |_context| {
            *root_router.lock().unwrap() = router_marker.clone();
            Ok(None)
        },
    )
    .with_tab_strip(TabStripProjectionLease::new(projection).with_proposal_port(port))
}

#[test]
fn public_root_rejects_old_correlation_until_fresh_lease_is_attached() {
    let tab = TabStripTabTarget::from_opaque_bytes(b"correlated-tab");
    let old = TabStripCorrelation::from_opaque_bytes(b"correlation-old");
    let fresh = TabStripCorrelation::from_opaque_bytes(b"correlation-fresh");
    let host = Arc::new(Mutex::new(tab_host_effects::HostState::default()));
    let accepted = Arc::new(Mutex::new(old.clone()));
    let rejections = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let mut root = root_with_port(
        tab_host_effects::projection_with_selectable(1, old, tab.clone(), true),
        CorrelatingPort {
            state: Arc::clone(&host),
            accepted: Arc::clone(&accepted),
            rejections: Arc::clone(&rejections),
        },
    );
    let context = egui::Context::default();
    context.enable_accesskit();
    let initial = frame(&context, &mut root, Vec::new());
    let old_id = ax_button_id(&initial, "失効対象");
    *accepted.lock().unwrap() = fresh.clone();
    let mut error = None;
    let _ = context.run_ui(tab_host_effects::input(ax_activate(old_id)), |ui| {
        error = root.show(ui).err();
    });
    assert!(matches!(error, Some(katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceRootFactoryError::Root(_))));
    assert_eq!(rejections.load(std::sync::atomic::Ordering::Relaxed), 1);
    assert!(host.lock().unwrap().selected.is_none());
    assert_eq!(host.lock().unwrap().operations, 0);
    root.synchronize_with_lease(tab_host_effects::lease_with_port(
        2,
        tab_host_effects::projection_with_selectable(2, fresh, tab.clone(), true),
        CorrelatingPort {
            state: Arc::clone(&host),
            accepted,
            rejections: Arc::clone(&rejections),
        },
    ))
    .unwrap();
    let fresh_frame = frame(&context, &mut root, Vec::new());
    frame(
        &context,
        &mut root,
        ax_activate(ax_button_id(&fresh_frame, "失効対象")),
    );
    assert_eq!(host.lock().unwrap().selected, Some(tab));
    assert_eq!(host.lock().unwrap().operations, 1);
    assert_eq!(rejections.load(std::sync::atomic::Ordering::Relaxed), 1);
}
