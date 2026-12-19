use super::*;

#[test]
fn sidebar_handles_all_modes_hover_width_bounds_and_foreign_actions() {
    let width = ResizableWidth {
        min: 160,
        max: 320,
        current: 240,
        persist_id: "sidebar-width".to_string(),
    };
    let mut sidebar = CollapsibleSidebar::new("Sidebar", width).hover_expand(false, true);
    let id = sidebar.state_id().clone();

    for (index, expected) in [
        (0, SidebarMode::Expanded),
        (1, SidebarMode::IconOnly),
        (2, SidebarMode::Collapsed),
        (3, SidebarMode::FloatingOverlay),
        (99, SidebarMode::FloatingOverlay),
    ] {
        assert!(
            sidebar
                .apply_action(&UiAction::set_selected_index(id.clone(), index))
                .handled
        );
        assert_eq!(expected, sidebar.mode_state());
    }

    assert!(
        sidebar
            .apply_action(&UiAction::set_value(id.clone(), "not-a-number"))
            .handled
    );
    assert_eq!(240, sidebar.width());
    assert!(
        sidebar
            .apply_action(&UiAction::set_value(id.clone(), "1"))
            .handled
    );
    assert_eq!(160, sidebar.width());
    assert!(
        sidebar
            .apply_action(&UiAction::hover(id.clone(), false))
            .handled
    );
    assert_eq!(SidebarMode::Collapsed, sidebar.mode_state());
    assert!(
        sidebar
            .apply_action(&UiAction::hover(id.clone(), true))
            .handled
    );
    assert_eq!(SidebarMode::Expanded, sidebar.mode_state());
    assert!(
        !sidebar
            .apply_action(&UiAction::press(
                katana_ui_core::render_model::UiStateId::new("other",)
            ))
            .handled
    );
    assert!(!sidebar.apply_action(&UiAction::press(id)).handled);

    let floating = UiTree::new(sidebar.mode(SidebarMode::FloatingOverlay));
    assert_eq!(
        katana_ui_core::render_model::UiZIndex::Value(80),
        floating.root().props().common.z_index
    );
    assert_eq!(3, floating.root().props().interaction.selected_index);

    let expanded = UiTree::new(CollapsibleSidebar::new(
        "Expanded",
        ResizableWidth {
            min: 160,
            max: 320,
            current: 240,
            persist_id: "expanded-width".to_string(),
        },
    ));
    assert_eq!(
        katana_ui_core::render_model::UiZIndex::Auto,
        expanded.root().props().common.z_index
    );
}

#[test]
fn virtualized_list_and_tree_compute_stable_visible_ranges() {
    let config = VirtualizationConfig {
        enabled: true,
        total_count: 10_000,
        viewport_offset: 900,
        viewport_height: 100,
        overscan: 2,
        row_height_provider: RowHeightProvider::Fixed { height: 20 },
        keep_focused_in_window: true,
        focused_index: Some(80),
    };
    let mut list = VirtualizedList::new("Rows", config.clone());
    assert_eq!(43, list.visible_range().start);
    assert_eq!(52, list.visible_range().end);
    assert_eq!(
        Some(80),
        list.visible_range().focused_row.map(|it| it.index)
    );

    let scroll = UiAction::set_value(list.state_id().clone(), "1000");
    assert!(list.apply_action(&scroll).handled);
    assert!(matches!(list.last_event(), VirtualizedEvent::Scrolled(_)));
    let focused = list.apply_action(&UiAction::set_selected_index(list.state_id().clone(), 88));
    assert!(focused.handled);
    assert!(matches!(list.last_event(), VirtualizedEvent::FocusKept(88)));
    let unsupported = list.apply_action(&UiAction::focus(list.state_id().clone()));
    let wrong_target = list.apply_action(&UiAction::set_value(
        katana_ui_core::render_model::UiStateId::new("other-list"),
        "1200",
    ));
    assert!(!unsupported.handled);
    assert!(!wrong_target.handled);
    let list_tree = UiTree::new(list);
    assert_eq!(UiNodeKind::VirtualizedList, list_tree.root().kind());
    assert!(list_tree.root().props().interaction.has_selection);

    let tree = VirtualizedTree::new("Tree", config).expanded_node("root");
    assert_eq!(10_000, tree.visible_range().aria_set_size);
    assert_eq!(UiNodeKind::VirtualizedTree, UiTree::new(tree).root().kind());
}
