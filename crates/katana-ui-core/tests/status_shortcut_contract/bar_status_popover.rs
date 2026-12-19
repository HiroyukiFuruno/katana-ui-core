use super::*;

#[test]
fn status_bar_keeps_single_message_compatible_and_rejects_mode_conflict() {
    let single = StatusBar::new("Ready").severity(UiTone::Success);
    let invalid = StatusBar::new("Status")
        .mode(StatusBarMode::MultiSegment)
        .message("Ready")
        .segment(StatusBarSegment::new("file", "README.md"));

    assert!(single.validate().is_empty());
    assert_eq!(
        vec![StatusBarContractViolation::MultiSegmentHasSingleMessage],
        invalid.validate()
    );

    let tree = UiTree::new(single);
    assert_eq!(UiNodeKind::StatusBar, tree.root().kind());
    assert_eq!(UiTone::Success, tree.root().props().status.severity);
}

#[test]
fn status_bar_groups_segments_by_alignment_and_reading_order() {
    let bar = StatusBar::new("Editor status")
        .mode(StatusBarMode::MultiSegment)
        .segment(
            StatusBarSegment::new("encoding", "UTF-8")
                .alignment(StatusBarSegmentAlignment::Trailing),
        )
        .segment(
            StatusBarSegment::new("file", "main.rs")
                .alignment(StatusBarSegmentAlignment::Leading)
                .accessibility_label("File main.rs"),
        )
        .segment(
            StatusBarSegment::new("lint", "0 warnings")
                .alignment(StatusBarSegmentAlignment::Center),
        )
        .segment(
            StatusBarSegment::new("cursor", "12:4").alignment(StatusBarSegmentAlignment::Trailing),
        );

    assert_eq!(
        vec!["file"],
        segment_ids(&bar, StatusBarSegmentAlignment::Leading)
    );
    assert_eq!(
        vec!["lint"],
        segment_ids(&bar, StatusBarSegmentAlignment::Center)
    );
    assert_eq!(
        vec!["encoding", "cursor"],
        segment_ids(&bar, StatusBarSegmentAlignment::Trailing)
    );
    assert_eq!(
        vec!["File main.rs", "0 warnings", "UTF-8", "12:4"],
        bar.live_region_labels()
    );

    let tree = UiTree::new(bar);
    let rendered = tree
        .root()
        .children()
        .iter()
        .map(|it| it.props().label.as_str())
        .collect::<Vec<_>>();
    assert_eq!(vec!["main.rs", "0 warnings", "UTF-8", "12:4"], rendered);
}

#[test]
fn status_bar_interactive_segment_emits_press_and_popover_event() {
    let mut bar = StatusBar::new("Usage")
        .mode(StatusBarMode::MultiSegment)
        .segment(
            StatusBarSegment::new("tokens", "75%")
                .interactive(true)
                .popover(StatusBarPopoverSpec::new("Usage", "Token budget")),
        );

    let events = bar.apply_action(&StatusBarAction::PressSegment {
        id: "tokens".to_string(),
    });

    assert_eq!(
        vec![
            StatusBarEvent::SegmentPressed {
                id: "tokens".to_string()
            },
            StatusBarEvent::SegmentPopoverOpened {
                id: "tokens".to_string()
            },
        ],
        events
    );
    assert_eq!(Some(&"tokens".to_string()), bar.state().open_popover());
}

#[test]
fn status_bar_popover_uses_shared_placement_engine_and_keyboard_activation() -> Result<(), String> {
    let mut bar = StatusBar::new("Usage")
        .mode(StatusBarMode::MultiSegment)
        .segment(
            StatusBarSegment::new("tokens", "75%")
                .interactive(true)
                .popover(StatusBarPopoverSpec::new("Usage", "Token budget")),
        );
    let request = PlacementRequest::new(
        AnchorKind::node_rect(UiNodeId::new("tokens"), Rect::new(20, 176, 40, 20)),
        Placement::BottomStart,
        Size::new(180, 96),
        Rect::new(0, 0, 240, 220),
    )
    .priority([Placement::BottomStart, Placement::TopStart]);

    let placement = bar
        .resolve_popover_placement("tokens", &request)
        .ok_or_else(|| "popover placement resolves through shared engine".to_string())?;
    let events = bar.apply_action(&StatusBarAction::ActivateSegment {
        id: "tokens".to_string(),
    });

    assert_eq!(Placement::TopStart, placement.placement_used);
    assert_eq!(
        vec![
            StatusBarEvent::SegmentPressed {
                id: "tokens".to_string()
            },
            StatusBarEvent::SegmentPopoverOpened {
                id: "tokens".to_string()
            },
        ],
        events
    );
    Ok(())
}

pub(super) fn segment_ids(bar: &StatusBar, alignment: StatusBarSegmentAlignment) -> Vec<&str> {
    bar.segments_for(alignment)
        .into_iter()
        .map(StatusBarSegment::id)
        .collect()
}
