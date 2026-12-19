use super::*;

#[test]
fn drop_target_rejects_mismatched_tag_without_indicator() {
    let target = DropTarget::new(UiNodeId::new("attachments")).accepted_tag(OS_FILE_LIST_TAG);
    let data = DragData::new("consumer/tab-id", serde_json::json!("tab-a"));
    let acceptance = target.accept(
        &data,
        DndPoint::new(8.0, 8.0),
        DndRect::new(0.0, 0.0, 100.0, 40.0),
    );

    assert_eq!(DropAcceptance::Reject, acceptance);
    assert!(acceptance.indicator().is_none());
}

#[test]
fn drag_metadata_count_insert_and_reserved_prefixes_are_explicit() {
    let metadata = DragMetadata::new().count(3).insert("source", "explorer");
    assert_eq!(Some("3"), metadata.get("count"));
    assert_eq!(Some("explorer"), metadata.get("source"));

    for prefix in [OS_TAG_PREFIX, KUC_TAG_PREFIX, CONSUMER_TAG_PREFIX] {
        assert!(
            DragData::new(format!("{prefix}item"), serde_json::Value::Null).has_reserved_prefix()
        );
    }
    assert!(!DragData::new("custom/item", serde_json::Value::Null).has_reserved_prefix());
}

#[test]
fn drop_indicator_switches_between_before_inside_and_after() {
    let target = DropTarget::new(UiNodeId::new("tree-row")).accepted_tag("consumer/tree-node");
    let data = DragData::new("consumer/tree-node", serde_json::json!({"id": "a"}));
    let rect = DndRect::new(0.0, 10.0, 240.0, 100.0);

    let before = target.accept(&data, DndPoint::new(16.0, 20.0), rect);
    let inside = target.accept(&data, DndPoint::new(16.0, 60.0), rect);
    let after = target.accept(&data, DndPoint::new(16.0, 104.0), rect);

    assert_eq!(Some(DropIndicatorKind::Before), before.indicator_kind());
    assert_eq!(Some(DropIndicatorKind::Inside), inside.indicator_kind());
    assert_eq!(Some(DropIndicatorKind::After), after.indicator_kind());
}

#[test]
fn horizontal_indicator_zero_extent_and_hidden_acceptance_are_explicit() {
    let data = DragData::new("consumer/tree-node", serde_json::json!({"id": "a"}));
    let mut target = DropTarget::new(UiNodeId::new("tree-row"))
        .accepted_tag("consumer/tree-node")
        .auto_scroll(AutoScrollPolicy::default());
    target.indicator_orientation = DropIndicatorOrientation::Horizontal;
    let rect = DndRect::new(10.0, 20.0, 100.0, 40.0);

    assert_eq!(
        Some(DropIndicatorKind::Before),
        target
            .accept(&data, DndPoint::new(20.0, 30.0), rect)
            .indicator_kind()
    );
    assert_eq!(
        0.0,
        DndRect::new(0.0, 0.0, 0.0, 10.0).horizontal_ratio(DndPoint::new(2.0, 5.0))
    );

    let hidden = DropAcceptance::Accept {
        effect: DropEffect::Move,
        indicator: DropIndicator::hidden(rect),
    };
    assert!(hidden.indicator().is_none());
    assert_eq!(DropEffect::Move, hidden.effect());
    assert_eq!(DropEffect::None, DropAcceptance::Reject.effect());
}

#[test]
fn keyboard_drag_tracks_target_changes_and_rejects_unsupported_drop_effects() {
    let source = DragSource::new(
        UiNodeId::new("source"),
        DragData::new("consumer/item", serde_json::json!("source")),
    )
    .keyboard_draggable(true);
    let first_focus = KeyboardDropTargetFocus::new(
        DropTarget::new(UiNodeId::new("first")).accepted_tag("consumer/item"),
        DndRect::new(0.0, 0.0, 100.0, 40.0),
        DndPoint::new(50.0, 20.0),
    );
    let second_focus = KeyboardDropTargetFocus::new(
        DropTarget::new(UiNodeId::new("second")).accepted_tag("consumer/item"),
        DndRect::new(0.0, 0.0, 100.0, 40.0),
        DndPoint::new(50.0, 20.0),
    );
    let picked_up = KeyboardDragState::idle().handle_key(
        KeyboardDragKey::Space,
        KeyboardDragContext::focused_source(source),
    );
    assert_eq!(
        Some("Picked up source"),
        picked_up
            .announcement
            .as_ref()
            .map(|announcement| announcement.message.as_str())
    );

    let first = picked_up.state.handle_key(
        KeyboardDragKey::ArrowRight,
        KeyboardDragContext::focused_target(first_focus.clone()),
    );
    let same = first.state.handle_key(
        KeyboardDragKey::ArrowRight,
        KeyboardDragContext::focused_target(first_focus),
    );
    assert!(matches!(
        same.events.as_slice(),
        [DragEvent::DragOver { .. }]
    ));

    let second = same.state.handle_key(
        KeyboardDragKey::ArrowRight,
        KeyboardDragContext::focused_target(second_focus),
    );
    assert!(matches!(
        second.events.as_slice(),
        [
            DragEvent::DragLeave { target },
            DragEvent::DragEnter { .. },
            DragEvent::DragOver { .. }
        ] if target.as_str() == "first"
    ));

    let copy_focus = KeyboardDropTargetFocus::new(
        DropTarget::new(UiNodeId::new("copy"))
            .accepted_tag("consumer/item")
            .effect(DropEffect::Copy),
        DndRect::new(0.0, 0.0, 100.0, 40.0),
        DndPoint::new(50.0, 20.0),
    );
    let unsupported = second.state.handle_key(
        KeyboardDragKey::Space,
        KeyboardDragContext::focused_target(copy_focus),
    );
    assert_eq!(KeyboardDragPhase::Dragging, unsupported.state.phase());
    assert!(unsupported.events.is_empty());

    let rejected_focus = KeyboardDropTargetFocus::new(
        DropTarget::new(UiNodeId::new("rejected")).accepted_tag("other"),
        DndRect::new(0.0, 0.0, 100.0, 40.0),
        DndPoint::new(50.0, 20.0),
    );
    let rejected = unsupported.state.handle_key(
        KeyboardDragKey::Enter,
        KeyboardDragContext::focused_target(rejected_focus),
    );
    assert_eq!(KeyboardDragPhase::Dragging, rejected.state.phase());
    assert!(rejected.events.is_empty());
}
