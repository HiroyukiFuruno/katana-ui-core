use super::*;

impl TabStripProposalPort for RecordingPort {
    fn forward_proposal(
        &mut self,
        proposal: TabStripProposal,
    ) -> Result<(), TabStripProposalPortError> {
        let operation = proposal.into_operation();
        if let TabStripProposalOperation::ReorderGroup {
            source,
            destination,
        } = &operation
        {
            let mut order = self.group_order.lock().unwrap();
            if let Some(source_index) = order.iter().position(|target| target == source) {
                let source = order.remove(source_index);
                let mut destination_index = order
                    .iter()
                    .position(|target| match destination {
                        TabStripGroupPlacement::Before(placement_target)
                        | TabStripGroupPlacement::After(placement_target) => {
                            target == placement_target
                        }
                        TabStripGroupPlacement::EndOfStrip => false,
                    })
                    .expect("reorder destination must remain in host order");
                if matches!(destination, TabStripGroupPlacement::After(_)) {
                    destination_index += 1;
                }
                order.insert(destination_index, source);
            }
        }
        self.operations.lock().unwrap().push(operation);
        Ok(())
    }
}

pub(super) fn frame(
    context: &egui::Context,
    root: &mut katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    let mut full = context.run_ui(input(events), |ui| {
        root.show(ui).unwrap();
    });
    full.textures_delta.clear();
    full
}

#[test]
fn public_group_drag_forwards_one_typed_reorder_from_accesskit_bounds() {
    let source = TabStripGroupTarget::from_opaque_bytes(b"group-a");
    let destination = TabStripGroupTarget::from_opaque_bytes(b"group-b");
    let initial_projection =
        TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"drag"))
            .group(
                TabStripGroupDescriptor::new(source.clone(), TabStripText::new("Group A"))
                    .capabilities(
                        TabStripGroupCapabilities::new()
                            .collapsible(true)
                            .draggable(true),
                    ),
            )
            .group(
                TabStripGroupDescriptor::new(destination.clone(), TabStripText::new("Group B"))
                    .capabilities(TabStripGroupCapabilities::new().collapsible(true)),
            );
    let recorded = Arc::new(Mutex::new(Vec::new()));
    let group_order = Arc::new(Mutex::new(vec![source.clone(), destination.clone()]));
    let lease = EguiTextCommandSurfaceHostProjectionLease::new(token(1), |_context| Ok(None))
        .with_tab_strip(
            TabStripProjectionLease::new(initial_projection).with_proposal_port(RecordingPort {
                operations: Arc::clone(&recorded),
                group_order: Arc::clone(&group_order),
            }),
        );
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease)
        .unwrap();
    let context = egui::Context::default();
    context.enable_accesskit();
    let initial = frame(&context, &mut root, Vec::new());
    let source_bounds = bounds(&initial, "Group A");
    let destination_bounds = bounds(&initial, "Group B");
    let source_point = source_bounds.center();
    let drop_point = egui::pos2(
        destination_bounds.max.x - 1.0,
        destination_bounds.center().y,
    );

    frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(source_point),
            egui::Event::PointerButton {
                pos: source_point,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::default(),
            },
        ],
    );
    frame(
        &context,
        &mut root,
        vec![egui::Event::PointerMoved(drop_point)],
    );
    frame(
        &context,
        &mut root,
        vec![egui::Event::PointerButton {
            pos: drop_point,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::default(),
        }],
    );
    frame(&context, &mut root, Vec::new());

    let operations = recorded.lock().unwrap();
    let reorder = operations
        .iter()
        .filter_map(|operation| match operation {
            TabStripProposalOperation::ReorderGroup {
                source: actual_source,
                destination: TabStripGroupPlacement::After(actual_destination),
            } => Some((actual_source, actual_destination)),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(reorder.len(), 1, "group drag must forward once");
    assert_eq!(*reorder[0].0, source);
    assert_eq!(*reorder[0].1, destination);
    assert_eq!(
        *group_order.lock().unwrap(),
        vec![destination.clone(), source.clone()]
    );

    let reordered = group_order.lock().unwrap().clone();
    root.synchronize_with_lease(
        EguiTextCommandSurfaceHostProjectionLease::new(token(2), |_context| Ok(None))
            .with_tab_strip(
                TabStripProjectionLease::new(projection(2, &reordered, true)).with_proposal_port(
                    RecordingPort {
                        operations: Arc::clone(&recorded),
                        group_order: Arc::clone(&group_order),
                    },
                ),
            ),
    )
    .unwrap();
    let reordered_frame = frame(&context, &mut root, Vec::new());
    assert!(bounds(&reordered_frame, "Group B").min.x < bounds(&reordered_frame, "Group A").min.x);
}
