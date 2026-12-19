use super::*;

#[test]
fn long_outline_reveals_expanded_children_by_wheel_keyboard_and_accesskit_with_clipped_hits() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let style = TextCommandSurfaceStyle::standard().expect("style");
    let active = std::rc::Rc::new(std::cell::Cell::new(true));
    let port = NavigationPort::new(&active, Port);
    let entries = expanded_entries();
    let mut state = PreviewPanelState::default();
    state
        .expanded
        .insert(vec!["outline".to_string(), "parent".to_string()]);
    let scroll_node =
        assert_initial_and_partial_clip(&context, &entries, &mut state, &style, &port);

    scroll_to_lower_row(&context, &entries, &mut state, &style, &port);

    assert_lower_row_hit(&context, &entries, &mut state, &style, &port);

    assert_accesskit_scroll(&context, &entries, &mut state, &style, &port, scroll_node);
}

pub(in super::super) fn expanded_entries() -> Vec<NavigationEntry> {
    vec![
        NavigationEntry::new("parent", "Parent", "outline parent")
            .child(
                NavigationEntry::new("first", "First", "outline first")
                    .target(NavigationTarget::new("first")),
            )
            .child(
                NavigationEntry::new("second", "Second", "outline second")
                    .target(NavigationTarget::new("second")),
            )
            .child(
                NavigationEntry::new("lower", "Lower", "outline lower")
                    .target(NavigationTarget::new("lower")),
            ),
    ]
}

pub(super) fn assert_initial_and_partial_clip(
    context: &egui::Context,
    entries: &[NavigationEntry],
    state: &mut PreviewPanelState,
    style: &TextCommandSurfaceStyle,
    port: &NavigationPort,
) -> egui::accesskit::NodeId {
    let (initial, plan, _) = show_frame(context, entries, state, style, port, Vec::new());
    assert!(plan.operations.iter().all(clipped_to_outline));
    let (_, partial, _) = show_frame(
        context,
        entries,
        state,
        style,
        port,
        wheel(-PARTIAL_SCROLL_DELTA),
    );
    assert_eq!(
        state.outline_scroll_offset(1, "outline"),
        PARTIAL_SCROLL_DELTA
    );
    assert!(partial.operations.iter().any(partially_clipped_texture));
    outline_scroll_node(&initial)
}

pub(super) fn scroll_to_lower_row(
    context: &egui::Context,
    entries: &[NavigationEntry],
    state: &mut PreviewPanelState,
    style: &TextCommandSurfaceStyle,
    port: &NavigationPort,
) {
    let _ = show_frame(
        context,
        entries,
        state,
        style,
        port,
        primary_click(outline_bounds().center()),
    );
    for _ in 0..KEY_SCROLL_REPEATS {
        let _ = show_frame(
            context,
            entries,
            state,
            style,
            port,
            vec![key(egui::Key::ArrowDown)],
        );
    }
    assert_eq!(state.outline_scroll_offset(1, "outline"), 44.0);
}

pub(super) fn assert_lower_row_hit(
    context: &egui::Context,
    entries: &[NavigationEntry],
    state: &mut PreviewPanelState,
    style: &TextCommandSurfaceStyle,
    port: &NavigationPort,
) {
    let (_, plan, submissions) = show_frame(
        context,
        entries,
        state,
        style,
        port,
        primary_click(outline_bounds().center()),
    );
    assert_eq!(submissions.len(), 1);
    assert_eq!(submissions[0].target.as_str(), "lower");
    assert!(plan.operations.iter().all(clipped_to_outline));
}

pub(super) fn assert_accesskit_scroll(
    context: &egui::Context,
    entries: &[NavigationEntry],
    state: &mut PreviewPanelState,
    style: &TextCommandSurfaceStyle,
    port: &NavigationPort,
    node: egui::accesskit::NodeId,
) {
    let _ = show_frame(
        context,
        entries,
        state,
        style,
        port,
        vec![scroll_request(node, egui::accesskit::Action::ScrollUp)],
    );
    assert_eq!(state.outline_scroll_offset(1, "outline"), 22.0);
    let _ = show_frame(
        context,
        entries,
        state,
        style,
        port,
        vec![scroll_request(node, egui::accesskit::Action::ScrollDown)],
    );
    assert_eq!(state.outline_scroll_offset(1, "outline"), 44.0);
}

pub(super) fn clipped_to_outline(
    operation: &crate::egui::text_surface::TextSurfacePaintOperation,
) -> bool {
    let clip = operation.clip_bounds;
    clip.x >= 0
        && clip.y >= 0
        && clip.x.saturating_add(clip.width as i32) <= OUTLINE_WIDTH as i32
        && clip.y.saturating_add(clip.height as i32) <= OUTLINE_HEIGHT as i32
}
