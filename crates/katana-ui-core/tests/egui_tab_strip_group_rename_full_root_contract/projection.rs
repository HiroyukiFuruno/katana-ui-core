use super::*;

impl TabStripProposalPort for RecordingPort {
    fn inline_rename_started(
        &mut self,
        receipt: katana_ui_core::egui::text_command_surface::TabStripInlineRenameStarted,
    ) -> Result<(), TabStripProposalPortError> {
        self.starts
            .lock()
            .unwrap()
            .push((receipt.group(), receipt.correlation()));
        Ok(())
    }

    fn forward_proposal(
        &mut self,
        proposal: TabStripProposal,
    ) -> Result<(), TabStripProposalPortError> {
        if let TabStripProposalOperation::RenameGroup { name, .. } = proposal.into_operation() {
            self.names.lock().unwrap().push(name.as_str().to_owned());
        }
        Ok(())
    }
}

pub(super) fn token(
    revision: u64,
) -> katana_ui_core::egui::text_command_surface::EguiTextCommandSurfacePresentationToken {
    let surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("rename-root").value("本文"),
        Vec::<UiTextSpan>::new(),
        TextSurfaceViewport::new(0, 0, 1280, 720),
    ));
    EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"rename-root-host",
        EguiTextCommandSurfacePresentation {
            text_state_id: Some(UiStateId::new("rename-root-text")),
            text: TextSurfacePresentation::from_props(surface.props()),
            toolbar: None,
            floating: None,
            search: None,
            context_menu: None,
        },
        TextCommandSurfaceStyle::standard().unwrap(),
    )
    .unwrap()
}

pub(super) fn projection(revision: u64, request_inline_rename: bool) -> TabStripProjection {
    projection_variant(
        revision,
        request_inline_rename,
        true,
        true,
        b"rename-group",
        b"rename-correlation",
        "Group name",
    )
}

pub(super) fn projection_variant(
    revision: u64,
    request_inline_rename: bool,
    renamable: bool,
    with_popup: bool,
    target: &'static [u8],
    correlation: &'static [u8],
    placeholder: &'static str,
) -> TabStripProjection {
    let mut group = TabStripGroupDescriptor::new(
        TabStripGroupTarget::from_opaque_bytes(target),
        TabStripText::new("Group"),
    )
    .capabilities(TabStripGroupCapabilities::new().renamable(renamable));
    if with_popup {
        group = group.popup(
            TabStripGroupPopupPresentation::new()
                .rename_placeholder(TabStripText::new(placeholder))
                .request_inline_rename(request_inline_rename)
                .rename_policy(TabStripRenamePolicy::OnChange),
        );
    }
    TabStripProjection::new(
        revision,
        TabStripCorrelation::from_opaque_bytes(correlation),
    )
    .group(group)
}

pub(super) fn replacement_projection() -> TabStripProjection {
    TabStripProjection::new(
        2,
        TabStripCorrelation::from_opaque_bytes(b"replacement-correlation"),
    )
    .group(
        TabStripGroupDescriptor::new(
            TabStripGroupTarget::from_opaque_bytes(b"replacement-group"),
            TabStripText::new("Replacement Group"),
        )
        .capabilities(TabStripGroupCapabilities::new().renamable(true))
        .popup(
            TabStripGroupPopupPresentation::new()
                .rename_placeholder(TabStripText::new("Replacement name"))
                .request_inline_rename(true)
                .rename_policy(TabStripRenamePolicy::OnChange),
        ),
    )
}

#[test]
fn public_full_root_escape_closes_rename_without_new_name_and_next_receipt_is_observable() {
    let starts = Arc::new(Mutex::new(Vec::new()));
    let names = Arc::new(Mutex::new(Vec::new()));
    let port = RecordingPort {
        starts: Arc::clone(&starts),
        names: Arc::clone(&names),
    };
    let lease = TabStripProjectionLease::new(projection(1, true)).with_proposal_port(port);
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(
            katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(
                token(1),
                |_| Ok(None),
            )
            .with_tab_strip(lease),
        )
        .unwrap();
    let context = egui::Context::default();
    frame(&context, &mut root, Vec::new());
    frame(&context, &mut root, Vec::new());
    frame(
        &context,
        &mut root,
        vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    let receipt = frame(&context, &mut root, Vec::new());
    assert!(
        !receipt.shapes.is_empty(),
        "subsequent frame remains renderable"
    );
    assert_eq!(starts.lock().unwrap().len(), 1);
    assert!(
        names.lock().unwrap().is_empty(),
        "Escape must not submit a name"
    );
}
