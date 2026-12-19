use super::*;

#[test]
fn nearest_visible_internal_end_does_not_require_global_end_capability() {
    let recorded = Arc::new(Mutex::new(Vec::new()));
    let projection = overflow_projection(1)
        .capabilities(TabStripSurfaceCapabilities::new().tab_drop_at_end_available(false));
    let mut root = EguiTextCommandSurfaceRootFactory::new().retain_with_lease(
        katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(token(1), |_| Ok(None))
            .with_tab_strip(TabStripProjectionLease::new(projection).with_proposal_port(RecordingPort(Arc::clone(&recorded))))
    ).unwrap();
    let context = egui::Context::default();
    let initial = overflow_frame(&context, &mut root, Vec::new());
    let start = bounds(&initial, "Overflow tab number 0").center();
    let edge = bounds(&initial, "Overflow tab number 1").max.x.min(260.0);
    assert!(bounds(&initial, "Overflow tab number 2").min.x >= 260.0);
    overflow_frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(start),
            egui::Event::PointerButton {
                pos: start,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    let pointer = egui::pos2(900.0, start.y);
    let feedback = overflow_frame(
        &context,
        &mut root,
        vec![egui::Event::PointerMoved(pointer)],
    );
    assert!((filled_rect(&feedback, INDICATOR_RGBA).center().x - edge).abs() < 0.1);
    overflow_frame(
        &context,
        &mut root,
        vec![egui::Event::PointerButton {
            pos: pointer,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    assert!(recorded.lock().unwrap().iter().any(|op| matches!(op, TabStripProposalOperation::FinishDrag { committed: true, destination: Some(TabStripTabPlacement::After(target)) } if target == &TabStripTabTarget::from_opaque_bytes(b"overflow-1"))));
}

#[test]
fn nearest_true_logical_end_still_requires_end_capability() {
    let recorded = Arc::new(Mutex::new(Vec::new()));
    let no_end = projection()
        .capabilities(TabStripSurfaceCapabilities::new().tab_drop_at_end_available(false));
    let mut root = EguiTextCommandSurfaceRootFactory::new().retain_with_lease(
        katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(token(1), |_| Ok(None))
            .with_tab_strip(TabStripProjectionLease::new(no_end).with_proposal_port(RecordingPort(Arc::clone(&recorded))))
    ).unwrap();
    let context = egui::Context::default();
    let initial = frame(&context, &mut root, Vec::new());
    let source = bounds(&initial, "Source tab with unequal width").center();
    let last = bounds(&initial, "CCCCCCCC");
    frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(source),
            egui::Event::PointerButton {
                pos: source,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    let pointer = egui::pos2(last.max.x + 100.0, source.y);
    let feedback = frame(
        &context,
        &mut root,
        vec![egui::Event::PointerMoved(pointer)],
    );
    assert!(has_fill(&feedback, GHOST_RGBA));
    assert!(
        !has_fill(&feedback, INDICATOR_RGBA),
        "unavailable logical end must not advertise a drop"
    );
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
    let operations = recorded.lock().unwrap();
    assert_eq!(
        operations
            .iter()
            .filter(|op| matches!(op, TabStripProposalOperation::CancelDrag))
            .count(),
        1
    );
    assert!(!operations.iter().any(|op| matches!(
        op,
        TabStripProposalOperation::FinishDrag {
            committed: true,
            ..
        }
    )));
}
