#![cfg(feature = "egui")]

use katana_ui_core::atom::TextArea;
use katana_ui_core::egui::text_command_surface::*;
use katana_ui_core::render_model::{UiStateId, UiTextSpan};
use katana_ui_core::text_surface::{
    TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
struct RecordingPort {
    starts: Arc<Mutex<Vec<(TabStripGroupTarget, TabStripCorrelation)>>>,
    names: Arc<Mutex<Vec<String>>>,
}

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

fn token(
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

fn frame(
    context: &egui::Context,
    root: &mut katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    context.enable_accesskit();
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280.0, 720.0),
            )),
            events,
            ..Default::default()
        },
        |ui| {
            root.show(ui).unwrap();
        },
    );
    output.textures_delta.clear();
    output
}

fn lease(
    rev: u64,
    port: &RecordingPort,
    label: Option<&str>,
    enabled: bool,
) -> EguiTextCommandSurfaceHostProjectionLease {
    let mut projection =
        TabStripProjection::new(rev, TabStripCorrelation::from_opaque_bytes(b"same"));
    if let Some(name) = label {
        projection = projection.group(
            TabStripGroupDescriptor::new(
                TabStripGroupTarget::from_opaque_bytes(b"group"),
                TabStripText::new(name),
            )
            .capabilities(TabStripGroupCapabilities::new().renamable(enabled))
            .popup(
                TabStripGroupPopupPresentation::new()
                    .rename_placeholder(TabStripText::new("Group name"))
                    .request_inline_rename(enabled)
                    .rename_policy(TabStripRenamePolicy::OnChange),
            ),
        );
    }
    EguiTextCommandSurfaceHostProjectionLease::new(token(rev), |_| Ok(None))
        .with_tab_strip(TabStripProjectionLease::new(projection).with_proposal_port(port.clone()))
}

fn setup() -> (RecordingPort, egui::Context, EguiTextCommandSurfaceHostRoot) {
    let port = RecordingPort::default();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1, &port, Some("Group"), true))
        .unwrap();
    let context = egui::Context::default();
    for _ in 0..3 {
        frame(&context, &mut root, vec![]);
    }
    (port, context, root)
}

fn value(output: egui::FullOutput) -> String {
    output
        .platform_output
        .accesskit_update
        .unwrap()
        .nodes
        .iter()
        .find_map(|(_, node)| {
            (node.label() == Some("Group name")).then(|| node.value().unwrap().to_owned())
        })
        .unwrap()
}

#[test]
fn identical_lease_preserves_the_edit_and_delivers_once() {
    for repeat in [false, true] {
        let (port, ctx, mut root) = setup();
        let before = value(frame(&ctx, &mut root, vec![egui::Event::Text("!".into())]));
        if repeat {
            root.synchronize_with_lease(lease(2, &port, Some("Group"), true))
                .unwrap();
        }
        let after = value(frame(&ctx, &mut root, vec![]));
        frame(&ctx, &mut root, vec![]);
        let names = port.names.lock().unwrap().clone();
        eprintln!("repeat={repeat} before={before} after={after} names={names:?}");
        assert_eq!(before, "Group!");
        assert_eq!(after, "Group!");
        assert_eq!(names, ["Group!"]);
        assert_eq!(port.starts.lock().unwrap().len(), 1);
    }
}

#[test]
fn identical_lease_preserves_select_all() {
    let (port, ctx, mut root) = setup();
    let select = egui::Event::Key {
        key: egui::Key::A,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::COMMAND,
    };
    frame(&ctx, &mut root, vec![select]);
    root.synchronize_with_lease(lease(2, &port, Some("Group"), true))
        .unwrap();
    assert_eq!(
        value(frame(
            &ctx,
            &mut root,
            vec![egui::Event::Text("New".into())]
        )),
        "New"
    );
}

#[test]
fn superseded_lease_drops_pending_change() {
    for (label, enabled) in [(Some("Other"), true), (None, true), (Some("Group"), false)] {
        let (port, ctx, mut root) = setup();
        frame(&ctx, &mut root, vec![egui::Event::Text("!".into())]);
        root.synchronize_with_lease(lease(2, &port, label, enabled))
            .unwrap();
        for _ in 0..2 {
            frame(&ctx, &mut root, vec![]);
        }
        assert!(port.names.lock().unwrap().is_empty());
    }
}
