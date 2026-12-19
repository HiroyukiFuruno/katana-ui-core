use super::*;

#[cfg(feature = "native-ime-evidence")]
#[test]
fn host_root_observation_drives_last_line_pointer_selection_at_both_limits()
-> Result<(), Box<dyn std::error::Error>> {
    let source = (1..=240)
        .map(|line| format!("KUC texture limit row {line:03}"))
        .collect::<Vec<_>>()
        .join("\n");
    let end = source.len().saturating_sub(1);
    let start = source[..end]
        .rfind('\n')
        .map_or(0, |offset| offset.saturating_add(1));
    let selection = Rc::new(Cell::new((end, end)));

    for limit in [4096, 2048] {
        let context = egui::Context::default();
        let surface = TextSurface::new(TextSurfaceProps::new(
            TextArea::new("texture-limit-host").value(source.clone()),
            vec![UiTextSpan::plain(&source)],
            TextSurfaceViewport::new(0, 0, 1280, 720),
        ));
        let mut presentation = TextSurfacePresentation::from_props(surface.props());
        presentation.selection_start = start;
        presentation.selection_end = end;
        let initial_presentation = EguiTextCommandSurfacePresentation {
            text_state_id: Some(UiStateId::new("texture-limit-host")),
            text: presentation.clone(),
            toolbar: None,
            floating: None,
            search: None,
            context_menu: None,
        };
        let lease = host_lease(1, &initial_presentation, Rc::clone(&selection));
        let mut root = EguiTextCommandSurfaceRootFactory::new()
            .retain_with_lease(lease)
            .expect("host root");
        let first_frame = host_frame(&context, &mut root, limit, Vec::new());
        first_frame
            .forward_events_once(&mut HostForwarder)
            .expect("initial frame");
        presentation.scroll_request = Some(TextSurfaceScrollRequest::new(
            TextSurfaceScrollRequestToken::new(format!("host-last-line-{limit}")),
            TextSurfaceScrollTarget::LogicalRow { logical_row: 239 },
            TextSurfaceScrollAlignment::Center,
        ));
        root.synchronize_with_lease(host_lease(
            2,
            &EguiTextCommandSurfacePresentation {
                text_state_id: Some(UiStateId::new("texture-limit-host")),
                text: presentation,
                toolbar: None,
                floating: None,
                search: None,
                context_menu: None,
            },
            Rc::clone(&selection),
        ))?;
        let applied = host_frame(&context, &mut root, limit, Vec::new());
        applied
            .forward_events_once(&mut HostForwarder)
            .expect("scroll frame");
        let frame = host_frame(&context, &mut root, limit, Vec::new());
        let first = frame
            .observe_unicode((start, start + 1))
            .map_err(|error| format!("first observation failed: {error:?}"))?;
        let last = frame
            .observe_unicode((end - 1, end))
            .map_err(|error| format!("last observation failed: {error:?}"))?;
        assert_eq!(first.hit_test().byte_start, start);
        assert_eq!(last.hit_test().byte_end, end);
        let first_point = egui::pos2(
            first.hit_test().query_x as f32,
            first.hit_test().query_y as f32,
        );
        let last_point = egui::pos2(
            last.hit_test().query_x as f32,
            last.hit_test().query_y as f32,
        );
        let midpoint = egui::pos2((first_point.x + last_point.x) / 2.0, first_point.y);
        let hover = host_frame(
            &context,
            &mut root,
            limit,
            vec![egui::Event::PointerMoved(first_point)],
        );
        hover
            .forward_events_once(&mut HostForwarder)
            .expect("hover");
        let pressed = host_frame(
            &context,
            &mut root,
            limit,
            vec![egui::Event::PointerButton {
                pos: first_point,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            }],
        );
        pressed
            .forward_events_once(&mut HostForwarder)
            .expect("press");
        let dragged = host_frame(
            &context,
            &mut root,
            limit,
            vec![egui::Event::PointerMoved(midpoint)],
        );
        dragged
            .forward_events_once(&mut HostForwarder)
            .expect("drag");
        let ended = host_frame(
            &context,
            &mut root,
            limit,
            vec![egui::Event::PointerMoved(last_point)],
        );
        ended.forward_events_once(&mut HostForwarder).expect("end");
        let released = host_frame(
            &context,
            &mut root,
            limit,
            vec![
                egui::Event::PointerMoved(last_point),
                egui::Event::PointerButton {
                    pos: last_point,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        released
            .forward_events_once(&mut HostForwarder)
            .expect("release");
        let (selection_start, selection_end) = selection.get();
        assert!(selection_start < selection_end);
        assert!(selection_start >= start);
        assert!(selection_end <= end);
    }
    Ok(())
}
