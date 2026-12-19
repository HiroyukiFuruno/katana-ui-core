use super::*;

pub(super) fn reordered_projection() -> TabStripProjection {
    let tab = |id: &'static [u8], label: &str| {
        TabStripTabDescriptor::new(
            TabStripTabTarget::from_opaque_bytes(id),
            TabStripText::new(label),
        )
        .capabilities(
            TabStripTabCapabilities::new()
                .draggable(true)
                .selectable(true),
        )
    };
    TabStripProjection::new(
        2,
        TabStripCorrelation::from_opaque_bytes(b"nearest-correlation"),
    )
    .tab(tab(b"right", "CCCCCCCC"))
    .tab(tab(b"middle", "B"))
    .tab(tab(b"source", "Source tab with unequal width"))
    .capabilities(TabStripSurfaceCapabilities::new().tab_drop_at_end_available(true))
    .drop_policy(TabStripDropPolicy::NearestGhostCenter)
}

pub(super) fn bounds(output: &egui::FullOutput, label: &str) -> egui::Rect {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(_, node)| {
                (node.label() == Some(label))
                    .then(|| node.bounds())
                    .flatten()
                    .map(|rect| {
                        egui::Rect::from_min_max(
                            egui::pos2(rect.x0 as f32, rect.y0 as f32),
                            egui::pos2(rect.x1 as f32, rect.y1 as f32),
                        )
                    })
            })
        })
        .expect(label)
}

pub(super) fn filled_rect(output: &egui::FullOutput, rgba: [u8; 4]) -> egui::Rect {
    let expected = egui::Color32::from_rgba_unmultiplied(rgba[0], rgba[1], rgba[2], rgba[3]);
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            Shape::Rect(rect) if rect.fill == expected => Some(rect.rect),
            _ => None,
        })
        .expect("painted rectangle")
}

#[test]
fn nearest_drop_after_lease_sync_moves_terminal_tab_to_strip_start() {
    let recorded = Arc::new(Mutex::new(Vec::new()));
    let lease = TabStripProjectionLease::new(projection())
        .with_proposal_port(RecordingPort(Arc::clone(&recorded)));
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
    root.synchronize_with_lease(
        katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(
            token(2),
            |_| Ok(None),
        )
        .with_tab_strip(
            TabStripProjectionLease::new(reordered_projection())
                .with_proposal_port(RecordingPort(Arc::clone(&recorded))),
        ),
    )
    .unwrap();
    let initial = frame(&context, &mut root, Vec::new());
    let first = bounds(&initial, "CCCCCCCC");
    let source = bounds(&initial, "Source tab with unequal width");
    let press = egui::pos2(source.min.x + 11.0, source.center().y);
    let center_offset = source.center().x - press.x;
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
    let pointer = egui::pos2(first.min.x - center_offset, press.y);
    let feedback = frame(
        &context,
        &mut root,
        vec![egui::Event::PointerMoved(pointer)],
    );
    assert!((filled_rect(&feedback, GHOST_RGBA).center().x - first.min.x).abs() < 0.1);
    assert!((filled_rect(&feedback, INDICATOR_RGBA).center().x - first.min.x).abs() < 0.1);
    frame(
        &context,
        &mut root,
        vec![egui::Event::PointerButton {
            pos: pointer,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    let operations = std::mem::take(&mut *recorded.lock().unwrap());
    assert!(operations.iter().any(|operation| matches!(
        operation,
        TabStripProposalOperation::FinishDrag {
            committed: true,
            destination: Some(TabStripTabPlacement::Before(target)),
        } if target == &TabStripTabTarget::from_opaque_bytes(b"right")
    )));
}

pub(super) fn overflow_projection(revision: u64) -> TabStripProjection {
    let mut projection = TabStripProjection::new(
        revision,
        TabStripCorrelation::from_opaque_bytes(b"overflow-correlation"),
    )
    .drop_policy(TabStripDropPolicy::NearestGhostCenter)
    .capabilities(TabStripSurfaceCapabilities::new().tab_drop_at_end_available(true));
    for i in 0..8 {
        projection = projection.tab(
            TabStripTabDescriptor::new(
                TabStripTabTarget::from_opaque_bytes(format!("overflow-{i}").into_bytes()),
                TabStripText::new(format!("Overflow tab number {i}")),
            )
            .capabilities(
                TabStripTabCapabilities::new()
                    .selectable(true)
                    .draggable(true),
            ),
        );
    }
    projection
}
