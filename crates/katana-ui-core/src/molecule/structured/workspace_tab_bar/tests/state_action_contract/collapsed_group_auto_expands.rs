use super::*;

#[test]
fn collapsed_group_auto_expands_after_drop_hover_delay() {
    let mut bar = WorkspaceTabBar::new("Workspace")
        .group(WorkspaceTabGroup::new("docs", "Docs").collapsed(true))
        .tab(WorkspaceTab::new("draft", "Draft").group_id("docs"));
    let delay = bar.options().collapsed_group_auto_expand_ms;

    let early = bar.apply_action(WorkspaceTabBarAction::HoverCollapsedGroupForDrop {
        group_id: "docs".into(),
        elapsed_ms: delay.saturating_sub(1),
    });
    let expanded = bar.apply_action(WorkspaceTabBarAction::HoverCollapsedGroupForDrop {
        group_id: "docs".into(),
        elapsed_ms: delay,
    });

    assert!(early.is_empty());
    assert_eq!(
        vec![WorkspaceTabBarEvent::GroupCollapseChanged {
            group_id: "docs".into(),
            collapsed: false
        }],
        expanded
    );
    assert!(!bar.options().groups[0].collapsed);
}

#[test]
fn tab_drag_lifecycle_sets_state_and_uses_drag_primitives() -> Result<(), String> {
    let mut bar = WorkspaceTabBar::new("Workspace").tab(
        WorkspaceTab::new("draft", "Draft")
            .icon("<svg/>")
            .dirty(true),
    );
    let tab_id = WorkspaceTabId::new("draft");

    let source = bar
        .drag_source(&tab_id)
        .ok_or_else(|| "drag source is missing".to_string())?;
    let target = bar
        .drop_target_for_tab(&tab_id)
        .ok_or_else(|| "drop target is missing".to_string())?;
    let preview = bar
        .drag_preview_for_tab(&tab_id)
        .ok_or_else(|| "drag preview is missing".to_string())?;
    let started = bar.apply_action(WorkspaceTabBarAction::StartDrag {
        tab_id: tab_id.clone(),
    });
    let cancelled = bar.apply_action(WorkspaceTabBarAction::CancelDrag);

    assert_eq!(CLOSEABLE_TAB_DRAG_TAG, source.payload.tag);
    assert_eq!(DropEffect::Move, target.effect);
    assert!(
        target
            .accepted_tags
            .contains(&CLOSEABLE_TAB_DRAG_TAG.to_string())
    );
    assert_eq!(
        DropIndicatorOrientation::Vertical,
        target.indicator_orientation
    );
    assert_eq!(
        UiNodeKind::DragPreview,
        crate::render_model::UiNode::from(preview).kind()
    );
    assert_eq!(
        vec![WorkspaceTabBarEvent::DragStarted {
            tab_id: tab_id.clone()
        }],
        started
    );
    assert_eq!(
        vec![WorkspaceTabBarEvent::DragEnded {
            tab_id,
            committed: false
        }],
        cancelled
    );
    assert!(!bar.state().drag_in_progress);
    Ok(())
}

#[test]
fn invalid_mutation_targets_are_noops_and_empty_history_does_not_restore() {
    let mut bar = WorkspaceTabBar::new("Workspace").tab(WorkspaceTab::new("one", "One"));
    let missing = WorkspaceTabId::new("missing");

    assert!(
        bar.apply_action(WorkspaceTabBarAction::AddTab {
            tab: WorkspaceTab::new("one", "Duplicate"),
            activate: true,
        })
        .is_empty()
    );
    assert!(
        bar.apply_action(WorkspaceTabBarAction::SelectTab {
            tab_id: missing.clone(),
        })
        .is_empty()
    );
    assert!(
        bar.apply_action(WorkspaceTabBarAction::CloseTab {
            tab_id: missing.clone(),
        })
        .is_empty()
    );
    assert!(
        bar.apply_action(WorkspaceTabBarAction::ConfirmClose {
            tab_id: missing.clone(),
        })
        .is_empty()
    );
    assert!(
        bar.apply_action(WorkspaceTabBarAction::MoveTab {
            tab_id: missing.clone(),
            to_visual_index: 0,
        })
        .is_empty()
    );
    assert!(
        bar.apply_action(WorkspaceTabBarAction::StartDrag { tab_id: missing })
            .is_empty()
    );
    assert!(
        bar.apply_action(WorkspaceTabBarAction::EndDrag { committed: true })
            .is_empty()
    );
    assert!(
        bar.apply_action(WorkspaceTabBarAction::RestoreClosedTab)
            .is_empty()
    );
}
