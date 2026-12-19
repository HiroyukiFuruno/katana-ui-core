use super::*;

#[test]
fn nearest_ghost_drop_uses_unequal_tab_geometry_and_opaque_boundaries() {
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
    let initial = frame(&context, &mut root, Vec::new());
    let source = bounds(&initial, "Source tab with unequal width");
    let middle = bounds(&initial, "B");
    let right = bounds(&initial, "CCCCCCCC");
    assert_ne!(source.width(), middle.width());
    assert_ne!(middle.width(), right.width());
    let boundary = (middle.max.x + right.min.x) / 2.0;

    let source_point = source.center();
    frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(source_point),
            egui::Event::PointerButton {
                pos: source_point,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    let feedback = frame(
        &context,
        &mut root,
        vec![egui::Event::PointerMoved(egui::pos2(
            boundary,
            source_point.y,
        ))],
    );
    assert!(has_fill(&feedback, GHOST_RGBA));
    assert!(has_fill(&feedback, INDICATOR_RGBA));
    let ghost = feedback
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            Shape::Rect(rect)
                if rect.fill == egui::Color32::from_rgba_unmultiplied(62, 83, 101, 230) =>
            {
                Some(rect.rect)
            }
            _ => None,
        })
        .expect("ghost bounds");
    assert_eq!(ghost.width(), source.width());
    assert!((ghost.center().x - boundary).abs() < 0.1);
    assert!(ghost.height() > 0.0);
    let indicator = feedback
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            Shape::Rect(rect)
                if rect.fill == egui::Color32::from_rgba_unmultiplied(121, 192, 255, 255) =>
            {
                Some(rect.rect)
            }
            _ => None,
        })
        .expect("drop indicator bounds");
    assert_eq!(indicator.width(), 2.0);
    assert!((indicator.center().x - boundary).abs() < 0.1);
    assert!(indicator.height() > 0.0);
    frame(
        &context,
        &mut root,
        vec![egui::Event::PointerButton {
            pos: egui::pos2(boundary, source_point.y),
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    let operations = std::mem::take(&mut *recorded.lock().unwrap());
    assert!(operations.iter().any(
        |operation| matches!(operation, TabStripProposalOperation::FinishDrag {
        committed: true,
        destination: Some(TabStripTabPlacement::Before(target)),
    } if target == &TabStripTabTarget::from_opaque_bytes(b"right"))
    ));
}

#[test]
fn nearest_ghost_uses_noncentral_drag_anchor_for_ghost_and_indicator_centers() {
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
    let initial = frame(&context, &mut root, Vec::new());
    let source = bounds(&initial, "Source tab with unequal width");
    let right = bounds(&initial, "CCCCCCCC");
    let boundary = (bounds(&initial, "B").max.x + right.min.x) / 2.0;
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
    let pointer = egui::pos2(boundary - center_offset, press.y);
    let feedback = frame(
        &context,
        &mut root,
        vec![egui::Event::PointerMoved(pointer)],
    );
    let ghost = filled_rect(&feedback, GHOST_RGBA);
    let indicator = filled_rect(&feedback, INDICATOR_RGBA);
    assert!((ghost.center().x - boundary).abs() < 0.1);
    assert!((indicator.center().x - boundary).abs() < 0.1);
    assert_eq!(ghost.width(), source.width());
    assert!(ghost.height() > 0.0);
    assert!(indicator.height() > 0.0);
}
