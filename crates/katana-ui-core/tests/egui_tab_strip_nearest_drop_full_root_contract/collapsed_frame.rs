use super::*;

pub(super) fn collapsed_only_projection() -> TabStripProjection {
    let tab = TabStripTabDescriptor::new(
        TabStripTabTarget::from_opaque_bytes(b"collapsed-tab"),
        TabStripText::new("Collapsed tab"),
    )
    .capabilities(TabStripTabCapabilities::new().draggable(true));
    TabStripProjection::new(
        1,
        TabStripCorrelation::from_opaque_bytes(b"collapsed-correlation"),
    )
    .group(
        TabStripGroupDescriptor::new(
            katana_ui_core::egui::text_command_surface::TabStripGroupTarget::from_opaque_bytes(
                b"collapsed-group",
            ),
            TabStripText::new("Collapsed group"),
        )
        .capabilities(
            TabStripGroupCapabilities::new()
                .collapsed(true)
                .collapsible(true),
        )
        .tab(tab),
    )
    .drop_policy(TabStripDropPolicy::NearestGhostCenter)
}

pub(super) fn frame(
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

#[test]
fn active_drag_cancels_once_on_empty_or_collapsed_reprojection() {
    for collapsed in [false, true] {
        let old = Arc::new(Mutex::new(Vec::new()));
        let new = Arc::new(Mutex::new(Vec::new()));
        let mut root = EguiTextCommandSurfaceRootFactory::new()
            .retain_with_lease(
                katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(token(1), |_| Ok(None))
                    .with_tab_strip(TabStripProjectionLease::new(projection()).with_proposal_port(RecordingPort(Arc::clone(&old)))),
            ).unwrap();
        let context = egui::Context::default();
        let initial = frame(&context, &mut root, Vec::new());
        let source = bounds(&initial, "Source tab with unequal width");
        let press = source.center();
        frame(
            &context,
            &mut root,
            vec![
                egui::Event::PointerMoved(press),
                egui::Event::PointerButton {
                    pos: press,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        let dragged = frame(
            &context,
            &mut root,
            vec![egui::Event::PointerMoved(press + egui::vec2(30.0, 0.0))],
        );
        assert!(has_fill(&dragged, GHOST_RGBA));
        let next = if collapsed {
            collapsed_only_projection()
        } else {
            TabStripProjection::new(2, TabStripCorrelation::from_opaque_bytes(b"empty-next"))
                .drop_policy(TabStripDropPolicy::NearestGhostCenter)
        };
        root.synchronize_with_lease(
            katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(token(2), |_| Ok(None))
                .with_tab_strip(TabStripProjectionLease::new(next).with_proposal_port(RecordingPort(Arc::clone(&new)))),
        ).unwrap();
        let after = frame(&context, &mut root, Vec::new());
        assert!(!has_fill(&after, GHOST_RGBA));
        assert!(!has_fill(&after, INDICATOR_RGBA));
        frame(
            &context,
            &mut root,
            vec![egui::Event::PointerButton {
                pos: press + egui::vec2(30.0, 0.0),
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
        );
        assert_eq!(
            old.lock()
                .unwrap()
                .iter()
                .filter(|op| matches!(op, TabStripProposalOperation::CancelDrag))
                .count(),
            1
        );
        assert!(new.lock().unwrap().is_empty());
    }
}

pub(super) fn overflow_frame(
    context: &egui::Context,
    root: &mut katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    context.enable_accesskit();
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(260.0, 300.0),
            )),
            events,
            time: Some(1.0 + context.cumulative_frame_nr() as f64),
            ..Default::default()
        },
        |ui| {
            root.show(ui).unwrap();
        },
    );
    output.textures_delta.clear();
    output
}
