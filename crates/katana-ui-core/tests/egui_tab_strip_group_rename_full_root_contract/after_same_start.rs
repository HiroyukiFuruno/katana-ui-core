use super::*;

impl TabStripProposalPort for BatchPriorityPort {
    fn accepts_proposal_batches(&self) -> bool {
        true
    }

    fn forward_proposal_batch(
        &mut self,
        batch: TabStripProposalBatch,
    ) -> Result<(), TabStripProposalPortError> {
        let operations = batch
            .into_proposals()
            .into_iter()
            .map(|proposal| match proposal.into_operation() {
                TabStripProposalOperation::RenameGroup { .. } => "rename",
                TabStripProposalOperation::RecolorGroup { .. } => "recolor",
                _ => "unexpected",
            })
            .collect();
        self.batches.lock().unwrap().push(operations);
        Ok(())
    }

    fn forward_proposal(
        &mut self,
        proposal: TabStripProposal,
    ) -> Result<(), TabStripProposalPortError> {
        if let TabStripProposalOperation::RenameGroup { name, .. } = proposal.into_operation() {
            self.individual_names
                .lock()
                .unwrap()
                .push(name.as_str().to_owned());
        }
        Ok(())
    }
}

#[test]
fn same_open_group_reissues_start_after_false_then_true_without_losing_draft_focus() {
    let starts = Arc::new(Mutex::new(Vec::new()));
    let names = Arc::new(Mutex::new(Vec::new()));
    let port = || RecordingPort {
        starts: Arc::clone(&starts),
        names: Arc::clone(&names),
    };
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(
            katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(
                token(1),
                |_| Ok(None),
            )
            .with_tab_strip(
                TabStripProjectionLease::new(projection(1, true)).with_proposal_port(port()),
            ),
        )
        .unwrap();
    let context = egui::Context::default();
    frame(&context, &mut root, Vec::new());
    frame(&context, &mut root, Vec::new());
    frame(&context, &mut root, Vec::new());
    assert_eq!(starts.lock().unwrap().len(), 1);

    root.synchronize_with_lease(
        katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(
            token(2),
            |_| Ok(None),
        )
        .with_tab_strip(
            TabStripProjectionLease::new(projection(2, false)).with_proposal_port(port()),
        ),
    )
    .unwrap();
    frame(&context, &mut root, Vec::new());
    root.synchronize_with_lease(
        katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(
            token(3),
            |_| Ok(None),
        )
        .with_tab_strip(
            TabStripProjectionLease::new(projection(3, true)).with_proposal_port(port()),
        ),
    )
    .unwrap();
    frame(&context, &mut root, Vec::new());
    frame(&context, &mut root, Vec::new());
    frame(&context, &mut root, Vec::new());
    let started = starts.lock().unwrap().clone();
    assert_eq!(started.len(), 2, "true re-projection reissues one start");
    assert!(started.iter().all(|(target, correlation)| {
        target == &TabStripGroupTarget::from_opaque_bytes(b"rename-group")
            && correlation == &TabStripCorrelation::from_opaque_bytes(b"rename-correlation")
    }));

    frame(
        &context,
        &mut root,
        vec![egui::Event::Ime(egui::ImeEvent::Commit(
            "継続入力".to_owned(),
        ))],
    );
    frame(&context, &mut root, Vec::new());
    let recorded_names = names.lock().unwrap().clone();
    assert_eq!(recorded_names.len(), 1, "draft input remains focused");
    assert!(recorded_names[0].contains("継続入力"));
    assert_eq!(
        starts.lock().unwrap().len(),
        2,
        "input does not duplicate start"
    );
}

#[test]
fn repeated_same_rename_projection_delivers_one_start_after_visible_frame() {
    let starts = Arc::new(Mutex::new(Vec::new()));
    let names = Arc::new(Mutex::new(Vec::new()));
    let make_port = || RecordingPort {
        starts: Arc::clone(&starts),
        names: Arc::clone(&names),
    };
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(
            katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(
                token(1),
                |_| Ok(None),
            )
            .with_tab_strip(
                TabStripProjectionLease::new(projection(1, true)).with_proposal_port(make_port()),
            ),
        )
        .unwrap();
    let context = egui::Context::default();

    frame(&context, &mut root, Vec::new());
    for revision in 2..=9 {
        root.synchronize_with_lease(
            katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(
                token(revision),
                |_| Ok(None),
            )
            .with_tab_strip(
                TabStripProjectionLease::new(projection(revision, true))
                    .with_proposal_port(make_port()),
            ),
        )
        .unwrap();
        frame(&context, &mut root, Vec::new());
    }

    assert_eq!(
        starts.lock().unwrap().as_slice(),
        [(
            TabStripGroupTarget::from_opaque_bytes(b"rename-group"),
            TabStripCorrelation::from_opaque_bytes(b"rename-correlation"),
        )]
    );
    assert!(names.lock().unwrap().is_empty());
}
