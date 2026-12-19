use super::*;

pub(super) fn colored_rects(output: &egui::FullOutput, color: RgbaColor) -> Vec<egui::Rect> {
    let expected =
        egui::Color32::from_rgba_unmultiplied(color.red, color.green, color.blue, color.alpha);
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            Shape::Rect(rect) if rect.fill == expected => Some(rect.rect),
            _ => None,
        })
        .collect()
}

pub(super) fn colored_group(
    target: &'static [u8],
    label: &str,
    colors: (RgbaColor, RgbaColor, RgbaColor, RgbaColor),
    collapsed: bool,
    with_member: bool,
) -> TabStripGroupDescriptor {
    let group = TabStripGroupDescriptor::new(
        TabStripGroupTarget::from_opaque_bytes(target),
        TabStripText::new(label),
    )
    .capabilities(
        TabStripGroupCapabilities::new()
            .collapsible(true)
            .collapsed(collapsed),
    )
    .color_presentation(TabStripGroupColorPresentation::new(
        colors.0, colors.1, colors.2, colors.3,
    ));
    if with_member {
        group.tab(
            TabStripTabDescriptor::new(
                TabStripTabTarget::from_opaque_bytes(target),
                TabStripText::new("member"),
            )
            .capabilities(TabStripTabCapabilities::new().selectable(true)),
        )
    } else {
        group
    }
}

#[test]
fn rejected_member_operation_does_not_leak_group_color_into_next_root_frame() {
    use katana_ui_core::egui::text_command_surface::{
        EguiTextCommandSurfaceHostProjectionLease, TabStripProposal, TabStripProposalOperation,
        TabStripProposalPort, TabStripProposalPortError,
    };
    use std::cell::Cell;
    use std::rc::Rc;

    struct RejectSelection(Rc<Cell<bool>>);
    impl TabStripProposalPort for RejectSelection {
        fn forward_proposal(
            &mut self,
            proposal: TabStripProposal,
        ) -> Result<(), TabStripProposalPortError> {
            if matches!(
                proposal.into_operation(),
                TabStripProposalOperation::SelectTab(_)
            ) {
                self.0.set(true);
                Err(TabStripProposalPortError::Rejected)
            } else {
                Ok(())
            }
        }
    }
    let rejected = Rc::new(Cell::new(false));
    let member = RgbaColor::new(207, 18, 49, 255);
    let background = RgbaColor::new(34, 45, 56, 255);
    let projection =
        TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"rejected-color"))
            .tab(
                TabStripTabDescriptor::new(
                    TabStripTabTarget::from_opaque_bytes(b"root"),
                    TabStripText::new("Root"),
                )
                .capabilities(TabStripTabCapabilities::new().selectable(true)),
            )
            .group(
                TabStripGroupDescriptor::new(
                    TabStripGroupTarget::from_opaque_bytes(b"group"),
                    TabStripText::new("Group"),
                )
                .color_presentation(TabStripGroupColorPresentation::new(
                    RgbaColor::new(20, 100, 200, 255),
                    background,
                    background,
                    member,
                ))
                .tab(
                    TabStripTabDescriptor::new(
                        TabStripTabTarget::from_opaque_bytes(b"member"),
                        TabStripText::new("Member"),
                    )
                    .capabilities(TabStripTabCapabilities::new().selectable(true)),
                ),
            );
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(
            EguiTextCommandSurfaceHostProjectionLease::new(token(1), |_| Ok(None)).with_tab_strip(
                TabStripProjectionLease::new(projection)
                    .with_proposal_port(RejectSelection(Rc::clone(&rejected))),
            ),
        )
        .unwrap();
    let context = egui::Context::default();
    context.enable_accesskit();
    let before = output(&context, &mut root);
    let nodes = &before
        .platform_output
        .accesskit_update
        .as_ref()
        .unwrap()
        .nodes;
    let (member_id, _) = nodes
        .iter()
        .find(|(_, node)| node.label() == Some("Member"))
        .unwrap();
    let mut failed = false;
    let mut failed_output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280.0, 720.0),
            )),
            events: vec![egui::Event::AccessKitActionRequest(
                egui::accesskit::ActionRequest {
                    target_tree: egui::accesskit::TreeId::ROOT,
                    action: egui::accesskit::Action::Click,
                    target_node: *member_id,
                    data: None,
                },
            )],
            ..Default::default()
        },
        |ui| {
            failed = root.show(ui).is_err();
        },
    );
    failed_output.textures_delta.clear();
    assert!(failed);
    assert!(rejected.get());
    let after = output(&context, &mut root);
    assert_eq!(colored_rects(&before, member).len(), 1);
    assert_eq!(
        colored_rects(&before, member),
        colored_rects(&after, member)
    );
}
