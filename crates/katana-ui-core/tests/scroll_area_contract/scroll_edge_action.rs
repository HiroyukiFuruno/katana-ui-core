use super::*;

#[test]
fn scroll_edge_event_is_emitted_when_clamped_to_bottom() {
    let mut area = ScrollArea::new()
        .axis(ScrollAxis::Vertical)
        .viewport(320, 200)
        .content_extent(320, 260);
    let events = area.apply_scroll_action(ScrollAreaAction::ScrollBy { dx: 0, dy: 120 });

    assert_eq!(
        vec![
            ScrollAreaEvent::Scrolled {
                target: area.state_id().clone(),
                x: 0,
                y: 60,
            },
            ScrollAreaEvent::ScrollEdgeReached {
                target: area.state_id().clone(),
                edge: ScrollEdge::Bottom,
            },
        ],
        events
    );
    assert!(events.iter().all(|event| event.target() == area.state_id()));
}

#[test]
fn ui_action_builders_dispatch_scroll_commands() {
    let mut area = ScrollArea::new()
        .axis(ScrollAxis::Both)
        .viewport(100, 100)
        .content_extent(300, 300);
    let result = area.apply_action(&UiAction::scroll_by(area.state_id().clone(), 40, 30));

    assert!(result.handled);
    assert_eq!("offset=40,30", result.after.value);
    assert_eq!("scroll_by", result.callback_log[0].action);

    let edge = area.apply_action(&UiAction::scroll_to(area.state_id().clone(), 200, 200));
    assert!(edge.handled);
    assert!(
        edge.callback_log
            .iter()
            .any(|entry| entry.after.contains("ScrollEdgeReached(Bottom)"))
    );
}

#[test]
fn ui_action_dispatch_covers_scroll_to_into_view_visibility_and_noop() {
    let mut area = ScrollArea::new()
        .axis(ScrollAxis::Both)
        .viewport(100, 100)
        .content_extent(300, 300)
        .offset(80, 80);
    let target = area.state_id().clone();

    assert!(
        area.apply_action(&UiAction::scroll_to(target.clone(), 120, 120))
            .handled
    );
    assert!(
        area.apply_action(&UiAction::scroll_into_view(
            target.clone(),
            UiRect::new(20, 20, 10, 10),
        ))
        .handled
    );
    for visibility in [UiScrollbarVisibility::Auto, UiScrollbarVisibility::Always] {
        assert!(
            area.apply_action(&UiAction::scrollbar_visibility(target.clone(), visibility,))
                .handled
        );
    }
    assert!(!area.apply_action(&UiAction::focus(target)).handled);
}

#[test]
fn scroll_to_current_offset_emits_only_current_edge_contracts() {
    let mut area = ScrollArea::new()
        .axis(ScrollAxis::Both)
        .viewport(100, 100)
        .content_extent(300, 300);
    let events = area.apply_scroll_action(ScrollAreaAction::ScrollTo { x: 0, y: 0 });

    assert_eq!(2, events.len());
    assert!(events.iter().all(|event| matches!(
        event,
        ScrollAreaEvent::ScrollEdgeReached {
            edge: ScrollEdge::Top | ScrollEdge::Left,
            ..
        }
    )));
}

#[test]
fn horizontal_scroll_clamps_vertical_offset_and_reports_top_right_edges() {
    let mut area = ScrollArea::new()
        .axis(ScrollAxis::Horizontal)
        .viewport(100, 100)
        .content_extent(240, 240)
        .offset(20, 80);

    assert_eq!(20, area.offset_x());
    assert_eq!(0, area.offset_y());

    let events = area.apply_scroll_action(ScrollAreaAction::ScrollTo { x: 140, y: 80 });
    assert_eq!(140, area.offset_x());
    assert_eq!(0, area.offset_y());
    assert!(events.iter().any(|event| {
        matches!(
            event,
            ScrollAreaEvent::ScrollEdgeReached {
                edge: ScrollEdge::Right,
                ..
            }
        )
    }));

    let events = area.apply_scroll_action(ScrollAreaAction::ScrollTo { x: 0, y: 80 });
    assert!(events.iter().any(|event| {
        matches!(
            event,
            ScrollAreaEvent::ScrollEdgeReached {
                edge: ScrollEdge::Left,
                ..
            }
        )
    }));
}

#[test]
fn vertical_scroll_reports_top_and_handles_negative_delta() {
    let mut area = ScrollArea::new()
        .axis(ScrollAxis::Vertical)
        .viewport(100, 100)
        .content_extent(100, 300)
        .offset(0, 80);

    let events = area.apply_scroll_action(ScrollAreaAction::ScrollBy { dx: 0, dy: -120 });
    assert_eq!(0, area.offset_y());
    assert!(events.iter().any(|event| {
        matches!(
            event,
            ScrollAreaEvent::ScrollEdgeReached {
                edge: ScrollEdge::Top,
                ..
            }
        )
    }));
}
