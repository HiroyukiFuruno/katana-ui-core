use super::*;

const PARTIAL_SCROLL_DELTA: f32 = 11.0;
const KEY_SCROLL_REPEATS: usize = 4;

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

pub(super) fn expanded_entries() -> Vec<NavigationEntry> {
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

fn assert_initial_and_partial_clip(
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

fn scroll_to_lower_row(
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

fn assert_lower_row_hit(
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

fn assert_accesskit_scroll(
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

fn clipped_to_outline(operation: &crate::egui::text_surface::TextSurfacePaintOperation) -> bool {
    let clip = operation.clip_bounds;
    clip.x >= 0
        && clip.y >= 0
        && clip.x.saturating_add(clip.width as i32) <= OUTLINE_WIDTH as i32
        && clip.y.saturating_add(clip.height as i32) <= OUTLINE_HEIGHT as i32
}

fn partially_clipped_texture(
    operation: &crate::egui::text_surface::TextSurfacePaintOperation,
) -> bool {
    matches!(
        &operation.kind,
        crate::egui::text_surface::TextSurfacePaintOperationKind::Texture { bounds, .. }
            if bounds.y < 0 && operation.clip_bounds.y == 0
    )
}

#[test]
fn fractional_wheel_offset_snaps_before_paint_and_tree_hit_testing() {
    let context = egui::Context::default();
    let style = TextCommandSurfaceStyle::standard().expect("style");
    let active = std::rc::Rc::new(std::cell::Cell::new(true));
    let port = NavigationPort::new(&active, Port);
    let entries = (0..3)
        .map(|index| {
            NavigationEntry::new(format!("entry-{index}"), "entry", "outline entry")
                .target(NavigationTarget::new(format!("target-{index}")))
        })
        .collect::<Vec<_>>();
    let mut state = PreviewPanelState::default();
    let _ = show_frame(&context, &entries, &mut state, &style, &port, wheel(-0.5));
    assert_eq!(state.outline_scroll_offset(1, "outline"), 0.5);
    let _ = show_frame(&context, &entries, &mut state, &style, &port, wheel(-0.5));
    assert_eq!(state.outline_scroll_offset(1, "outline"), 1.0);
    let (_, _, submissions) = show_frame(
        &context,
        &entries,
        &mut state,
        &style,
        &port,
        primary_click(egui::pos2(OUTLINE_WIDTH / 2.0, 21.1)),
    );
    assert_eq!(submissions.len(), 1);
    assert_eq!(submissions[0].target.as_str(), "target-1");
}

#[test]
fn outline_scroll_offsets_reset_when_the_projection_identity_changes() {
    let mut state = PreviewPanelState::default();
    state.set_outline_scroll_offset(1, "outline", 22.0);
    state.set_outline_scroll_offset(1, "other", 11.0);
    assert_eq!(state.outline_scroll_offset(1, "outline"), 22.0);
    assert_eq!(state.outline_scroll_offset(1, "other"), 11.0);
    assert_eq!(state.outline_scroll_offset(2, "outline"), 0.0);
    assert_eq!(state.outline_scroll_offset(2, "other"), 0.0);
}

#[test]
fn outline_wheel_line_and_page_units_use_panel_height_and_consume_the_event() {
    let context = egui::Context::default();
    let style = TextCommandSurfaceStyle::standard().expect("style");
    let active = std::rc::Rc::new(std::cell::Cell::new(true));
    let port = NavigationPort::new(&active, Port);
    let entries = (0..6)
        .map(|index| NavigationEntry::new(format!("entry-{index}"), "entry", "outline entry"))
        .collect::<Vec<_>>();
    let mut state = PreviewPanelState::default();
    let _ = show_frame(
        &context,
        &entries,
        &mut state,
        &style,
        &port,
        wheel_with_unit(-1.0, egui::MouseWheelUnit::Line),
    );
    assert_eq!(state.outline_scroll_offset(1, "outline"), 22.0);
    assert!(context.input(|input| {
        !input
            .raw
            .events
            .iter()
            .any(|event| matches!(event, egui::Event::MouseWheel { .. }))
    }));
    let _ = show_frame(
        &context,
        &entries,
        &mut state,
        &style,
        &port,
        wheel_with_unit(-1.0, egui::MouseWheelUnit::Page),
    );
    assert_eq!(
        state.outline_scroll_offset(1, "outline"),
        22.0 + OUTLINE_HEIGHT
    );
}
