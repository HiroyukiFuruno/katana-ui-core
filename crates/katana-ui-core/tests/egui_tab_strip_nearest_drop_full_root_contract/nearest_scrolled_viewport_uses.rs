use super::*;

#[test]
fn nearest_scrolled_viewport_uses_visible_boundaries_and_start_port_once() {
    for (move_right, cancel) in [(false, false), (true, false), (true, true)] {
        let started = Arc::new(Mutex::new(Vec::new()));
        let replacement = Arc::new(Mutex::new(Vec::new()));
        let mut root = EguiTextCommandSurfaceRootFactory::new().retain_with_lease(
            katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(token(1), |_| Ok(None))
                .with_tab_strip(TabStripProjectionLease::new(overflow_projection(1)).with_proposal_port(RecordingPort(Arc::clone(&started))))
        ).unwrap();
        let context = egui::Context::default();
        let initial = overflow_frame(&context, &mut root, Vec::new());
        let mut tabs: Vec<_> = (0..8)
            .map(|i| (i, bounds(&initial, &format!("Overflow tab number {i}"))))
            .collect();
        overflow_frame(
            &context,
            &mut root,
            vec![
                egui::Event::PointerMoved(egui::pos2(100.0, 15.0)),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(-240.0, 0.0),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Wheel,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        let mut settled = false;
        for _ in 0..80 {
            let previous = tabs[0].1;
            let scrolled = overflow_frame(&context, &mut root, Vec::new());
            if let Some(update) = scrolled.platform_output.accesskit_update.as_ref() {
                for (index, rect) in &mut tabs {
                    let label = format!("Overflow tab number {index}");
                    if let Some(value) = update.nodes.iter().find_map(|(_, node)| {
                        (node.label() == Some(label.as_str()))
                            .then(|| node.bounds())
                            .flatten()
                    }) {
                        *rect = egui::Rect::from_min_max(
                            egui::pos2(value.x0 as f32, value.y0 as f32),
                            egui::pos2(value.x1 as f32, value.y1 as f32),
                        );
                    }
                }
            }
            if tabs[0].1.min.x < 0.0 && (tabs[0].1.min.x - previous.min.x).abs() < 0.01 {
                settled = true;
                break;
            }
        }
        assert!(settled, "scroll geometry should settle before the drag");
        let visible: Vec<_> = tabs
            .iter()
            .filter(|(_, rect)| rect.max.x > 0.0 && rect.min.x < 260.0)
            .collect();
        let (first_index, first_rect) = **visible.first().expect("visible first");
        let (last_index, last_rect) = **visible.last().expect("visible last");
        assert!(
            first_index > 0,
            "wheel must scroll the first tab completely out"
        );
        assert!(last_index < 7, "fixture requires a nonvisible suffix");
        let (_, source_rect) = **visible
            .iter()
            .max_by(|a, b| {
                a.1.intersect(egui::Rect::from_min_max(
                    egui::pos2(0.0, 0.0),
                    egui::pos2(260.0, 300.0),
                ))
                .width()
                .total_cmp(
                    &b.1.intersect(egui::Rect::from_min_max(
                        egui::pos2(0.0, 0.0),
                        egui::pos2(260.0, 300.0),
                    ))
                    .width(),
                )
            })
            .unwrap();
        let visible_source = source_rect.intersect(egui::Rect::from_min_max(
            egui::pos2(0.0, 0.0),
            egui::pos2(260.0, 300.0),
        ));
        let press = visible_source.center();
        let desired_x = if move_right {
            last_rect.max.x.min(260.0)
        } else {
            first_rect.min.x.max(0.0)
        };
        let pointer = egui::pos2(desired_x - (source_rect.center().x - press.x), press.y);
        overflow_frame(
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
        let feedback = overflow_frame(
            &context,
            &mut root,
            vec![egui::Event::PointerMoved(pointer)],
        );
        assert!(
            (filled_rect(&feedback, GHOST_RGBA).center().x - desired_x).abs() < 0.1,
            "ghost={:?}, expected={desired_x}, source={source_rect:?}, press={press:?}, pointer={pointer:?}",
            filled_rect(&feedback, GHOST_RGBA)
        );
        assert!((filled_rect(&feedback, INDICATOR_RGBA).center().x - desired_x).abs() < 0.1);
        root.synchronize_with_lease(
            katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(token(2), |_| Ok(None))
                .with_tab_strip(TabStripProjectionLease::new(overflow_projection(2)).with_proposal_port(RecordingPort(Arc::clone(&replacement))))
        ).unwrap();
        overflow_frame(&context, &mut root, Vec::new());
        let event = if cancel {
            egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }
        } else {
            egui::Event::PointerButton {
                pos: pointer,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }
        };
        overflow_frame(&context, &mut root, vec![event]);
        let operations = started.lock().unwrap();
        assert_eq!(
            operations
                .iter()
                .filter(|op| matches!(
                    op,
                    TabStripProposalOperation::FinishDrag { .. }
                        | TabStripProposalOperation::CancelDrag
                ))
                .count(),
            1
        );
        if cancel {
            assert!(
                operations
                    .iter()
                    .any(|op| matches!(op, TabStripProposalOperation::CancelDrag))
            );
        } else if move_right {
            let target =
                TabStripTabTarget::from_opaque_bytes(format!("overflow-{last_index}").into_bytes());
            assert!(operations.iter().any(|op| matches!(op, TabStripProposalOperation::FinishDrag { committed: true, destination: Some(TabStripTabPlacement::After(value)) } if value == &target)));
        } else {
            let target = TabStripTabTarget::from_opaque_bytes(
                format!("overflow-{first_index}").into_bytes(),
            );
            assert!(operations.iter().any(|op| matches!(op, TabStripProposalOperation::FinishDrag { committed: true, destination: Some(TabStripTabPlacement::Before(value)) } if value == &target)));
        }
        assert!(
            replacement.lock().unwrap().is_empty(),
            "terminal stays on the start port"
        );
    }
}
