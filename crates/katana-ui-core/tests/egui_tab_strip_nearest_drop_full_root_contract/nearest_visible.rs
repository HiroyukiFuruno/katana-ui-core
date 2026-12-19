use super::*;

#[test]
fn nearest_ghost_left_right_and_tie_are_stable_and_cancel_is_typed() {
    let (start_feedback, start_operations) = run_drag(DropLocation::Start, false);
    assert!(has_fill(&start_feedback, GHOST_RGBA));
    assert!(start_operations.iter().any(|operation| matches!(
        operation,
        TabStripProposalOperation::FinishDrag {
            committed: true,
            destination: Some(TabStripTabPlacement::Before(target)),
        } if target == &TabStripTabTarget::from_opaque_bytes(b"source")
    )));

    let (left_feedback, left_operations) = run_drag(DropLocation::LeftOfBoundary, false);
    assert!(has_fill(&left_feedback, GHOST_RGBA));
    assert!(left_operations.iter().any(|operation| matches!(
        operation,
        TabStripProposalOperation::FinishDrag {
            committed: true,
            destination: Some(TabStripTabPlacement::Before(_))
        }
    )));

    let (tie_feedback, tie_operations) = run_drag(DropLocation::Tie, false);
    assert!(has_fill(&tie_feedback, GHOST_RGBA));
    assert!(tie_operations.iter().any(|operation| matches!(operation, TabStripProposalOperation::FinishDrag { committed: true, destination: Some(TabStripTabPlacement::Before(target)), } if target == &TabStripTabTarget::from_opaque_bytes(b"middle"))));

    let (right_feedback, right_operations) = run_drag(DropLocation::End, false);
    assert!(has_fill(&right_feedback, GHOST_RGBA));
    assert!(right_operations.iter().any(|operation| matches!(
        operation,
        TabStripProposalOperation::FinishDrag {
            committed: true,
            destination: Some(TabStripTabPlacement::EndOfStrip)
        }
    )));

    let (_, cancelled_operations) = run_drag(DropLocation::RightOfBoundary, true);
    assert!(
        cancelled_operations
            .iter()
            .any(|operation| matches!(operation, TabStripProposalOperation::CancelDrag))
    );
    assert!(!cancelled_operations.iter().any(|operation| matches!(
        operation,
        TabStripProposalOperation::FinishDrag {
            committed: true,
            ..
        }
    )));
}

#[test]
fn nearest_drop_with_no_visible_tabs_is_fail_closed_for_empty_and_collapsed_headers() {
    for projection in [
        TabStripProjection::new(
            1,
            TabStripCorrelation::from_opaque_bytes(b"empty-correlation"),
        )
        .drop_policy(TabStripDropPolicy::NearestGhostCenter),
        collapsed_only_projection(),
    ] {
        let recorded = Arc::new(Mutex::new(Vec::new()));
        let lease = TabStripProjectionLease::new(projection)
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
        let output = frame(&context, &mut root, Vec::new());
        assert!(!has_fill(&output, GHOST_RGBA));
        assert!(!has_fill(&output, INDICATOR_RGBA));
        assert!(recorded.lock().unwrap().is_empty());
    }
}

#[test]
fn nearest_overflow_uses_visible_edge_instead_of_logical_end() {
    let recorded = Arc::new(Mutex::new(Vec::new()));
    let mut root = EguiTextCommandSurfaceRootFactory::new().retain_with_lease(
        katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(token(1), |_| Ok(None))
            .with_tab_strip(TabStripProjectionLease::new(overflow_projection(1)).with_proposal_port(RecordingPort(Arc::clone(&recorded))))
    ).unwrap();
    let context = egui::Context::default();
    let initial = overflow_frame(&context, &mut root, Vec::new());
    let source = bounds(&initial, "Overflow tab number 0");
    let candidate = bounds(&initial, "Overflow tab number 1");
    assert!(candidate.min.x < 260.0 && candidate.max.x > 0.0);
    assert!(
        bounds(&initial, "Overflow tab number 2").min.x >= 260.0,
        "fixture requires an offscreen suffix"
    );
    let start = source.center();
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
    let end = egui::pos2(900.0, start.y);
    let output = overflow_frame(&context, &mut root, vec![egui::Event::PointerMoved(end)]);
    let indicator = filled_rect(&output, INDICATOR_RGBA);
    assert!(
        (indicator.center().x - candidate.max.x.min(260.0)).abs() < 0.1,
        "indicator must use the last visible edge"
    );
    overflow_frame(
        &context,
        &mut root,
        vec![egui::Event::PointerButton {
            pos: end,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    let operations = recorded.lock().unwrap();
    assert!(operations.iter().any(|operation| matches!(operation, TabStripProposalOperation::FinishDrag { committed: true, destination: Some(TabStripTabPlacement::After(target)) } if target == &TabStripTabTarget::from_opaque_bytes(b"overflow-1"))));
}
