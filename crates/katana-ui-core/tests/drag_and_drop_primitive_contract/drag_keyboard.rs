use super::*;

#[test]
fn drag_source_adds_each_allowed_effect_only_once() {
    let source = DragSource::new(
        UiNodeId::new("source"),
        DragData::new("consumer/item", serde_json::Value::Null),
    )
    .allowed_effect(DropEffect::Copy)
    .allowed_effect(DropEffect::Copy);

    assert!(source.allows_effect(DropEffect::Copy));
    assert_eq!(2, source.allowed_effects.len());
}

#[test]
fn keyboard_drag_drops_after_space_pickup_arrow_focus_and_space_drop() {
    let source = DragSource::new(
        UiNodeId::new("tab-a"),
        DragData::new("katana-ui-core/tab-id", serde_json::json!("tab-a"))
            .metadata(DragMetadata::new().label("Tab A")),
    )
    .keyboard_draggable(true)
    .allowed_effect(DropEffect::Move);
    let target = DropTarget::new(UiNodeId::new("tab-b"))
        .accepted_tag("katana-ui-core/tab-id")
        .effect(DropEffect::Move);
    let focus = KeyboardDropTargetFocus::new(
        target,
        DndRect::new(0.0, 0.0, 120.0, 32.0),
        DndPoint::new(90.0, 16.0),
    );
    let state = KeyboardDragState::idle();

    let picked_up = state.handle_key(
        KeyboardDragKey::Space,
        KeyboardDragContext::focused_source(source),
    );
    let moved = picked_up.state.handle_key(
        KeyboardDragKey::ArrowRight,
        KeyboardDragContext::focused_target(focus.clone()),
    );
    let dropped = moved.state.handle_key(
        KeyboardDragKey::Space,
        KeyboardDragContext::focused_target(focus),
    );

    assert!(matches!(
        picked_up.events.as_slice(),
        [DragEvent::DragStart { .. }]
    ));
    assert!(matches!(
        moved.events.as_slice(),
        [DragEvent::DragEnter { .. }, DragEvent::DragOver { .. }]
    ));
    assert!(matches!(
        dropped.events.as_slice(),
        [
            DragEvent::Drop {
                effect: DropEffect::Move,
                ..
            },
            DragEvent::DragEnd {
                committed: true,
                ..
            }
        ]
    ));
}

#[test]
fn keyboard_escape_emits_cancel_then_uncommitted_end() {
    let source = DragSource::new(
        UiNodeId::new("tree-row-a"),
        DragData::new("consumer/tree-node", serde_json::json!({"id": "a"})),
    )
    .keyboard_draggable(true);
    let state = KeyboardDragState::idle()
        .handle_key(
            KeyboardDragKey::Enter,
            KeyboardDragContext::focused_source(source),
        )
        .state;

    let cancelled = state.handle_key(
        KeyboardDragKey::Escape,
        KeyboardDragContext::empty(UiNodeId::new("tree-row-a")),
    );

    assert!(matches!(cancelled.events.as_slice(), [
            DragEvent::DragCancel { reason, .. },
            DragEvent::DragEnd { committed: false, .. }
        ] if reason == DRAG_CANCEL_REASON_KEYBOARD_ESCAPE));
}

#[test]
fn keyboard_drag_ignores_invalid_starts_idle_movement_and_missing_targets() {
    let idle = KeyboardDragState::idle();
    assert_eq!(KeyboardDragPhase::Idle, idle.phase());

    let idle_move = idle.handle_key(
        KeyboardDragKey::ArrowLeft,
        KeyboardDragContext::empty(UiNodeId::new("none")),
    );
    assert_eq!(KeyboardDragPhase::Idle, idle_move.state.phase());
    assert!(idle_move.events.is_empty());
    assert!(idle_move.announcement.is_none());

    let missing_source = idle.handle_key(
        KeyboardDragKey::Space,
        KeyboardDragContext::empty(UiNodeId::new("none")),
    );
    assert_eq!(KeyboardDragPhase::Idle, missing_source.state.phase());

    let disabled_source = DragSource::new(
        UiNodeId::new("disabled"),
        DragData::new("consumer/item", serde_json::json!("disabled")),
    );
    let disabled = idle.handle_key(
        KeyboardDragKey::Enter,
        KeyboardDragContext::focused_source(disabled_source),
    );
    assert_eq!(KeyboardDragPhase::Idle, disabled.state.phase());

    let active_source = DragSource::new(
        UiNodeId::new("source"),
        DragData::new("consumer/item", serde_json::json!("source")),
    )
    .keyboard_draggable(true);
    let dragging = idle
        .handle_key(
            KeyboardDragKey::Space,
            KeyboardDragContext::focused_source(active_source),
        )
        .state;
    assert_eq!(KeyboardDragPhase::Dragging, dragging.phase());
    let no_target = dragging.handle_key(
        KeyboardDragKey::ArrowDown,
        KeyboardDragContext::empty(UiNodeId::new("none")),
    );
    assert_eq!(KeyboardDragPhase::Dragging, no_target.state.phase());
    assert!(no_target.events.is_empty());
    let no_drop_target = no_target.state.handle_key(
        KeyboardDragKey::Space,
        KeyboardDragContext::empty(UiNodeId::new("none")),
    );
    assert_eq!(KeyboardDragPhase::Dragging, no_drop_target.state.phase());
    assert!(no_drop_target.events.is_empty());
}
