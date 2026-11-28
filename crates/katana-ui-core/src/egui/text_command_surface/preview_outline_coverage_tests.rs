use super::*;

fn expandable_entries() -> Vec<NavigationEntry> {
    vec![
        NavigationEntry::new("parent", "Parent", "outline parent").child(
            NavigationEntry::new("child", "Child", "outline child")
                .target(NavigationTarget::new("child")),
        ),
    ]
}

#[test]
fn expanded_parent_click_collapses_without_dispatching_and_hides_its_child() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let style = TextCommandSurfaceStyle::standard().expect("style");
    let active = std::rc::Rc::new(std::cell::Cell::new(true));
    let port = NavigationPort::new(&active, Port);
    let entries = expandable_entries();
    let path = vec!["outline".to_string(), "parent".to_string()];
    let mut state = PreviewPanelState::default();
    state.expanded.insert(path.clone());

    crate::egui::run_ui_discard(&context, raw_input(Vec::new()), |ui| {
        let mut painter = NavigationPainter::new();
        let mut plan = paint_plan(outline_bounds());
        let result = outline(ui, &mut painter, &mut plan, &style, &port).activate_row_at(
            &TreeView::new("")
                .toggle_trigger_area(crate::molecule::DisclosureTriggerArea::WholeElement)
                .item(TreeNode::new("parent", "Parent", 0).directory()),
            &path,
            &entries[0],
            &mut state,
            OutlineViewport {
                bounds: outline_bounds(),
                scroll_offset: 0.0,
            },
            egui::pos2(0.0, 0.0),
        );
        assert!(result.is_none());
    });
    assert!(!state.expanded.contains(&path));

    let (output, _, _) = show_frame(&context, &entries, &mut state, &style, &port, Vec::new());
    assert!(
        output
            .platform_output
            .accesskit_update
            .as_ref()
            .is_some_and(|update| update
                .nodes
                .iter()
                .all(|(_, node)| node.label() != Some("outline child")))
    );
}

#[test]
fn keyboard_arrow_up_reverses_a_retained_outline_scroll_offset() {
    let context = egui::Context::default();
    let style = TextCommandSurfaceStyle::standard().expect("style");
    let active = std::rc::Rc::new(std::cell::Cell::new(true));
    let port = NavigationPort::new(&active, Port);
    let entries = super::preview_outline_scroll_tests::expanded_entries();
    let mut state = PreviewPanelState::default();
    state
        .expanded
        .insert(vec!["outline".to_string(), "parent".to_string()]);

    let _ = show_frame(&context, &entries, &mut state, &style, &port, Vec::new());
    let _ = show_frame(
        &context,
        &entries,
        &mut state,
        &style,
        &port,
        primary_click(outline_bounds().center()),
    );
    let _ = show_frame(&context, &entries, &mut state, &style, &port, Vec::new());
    for _ in 0..4 {
        let _ = show_frame(
            &context,
            &entries,
            &mut state,
            &style,
            &port,
            vec![key(egui::Key::ArrowDown)],
        );
    }
    assert_eq!(state.outline_scroll_offset(1, "outline"), 44.0);
    let _ = show_frame(
        &context,
        &entries,
        &mut state,
        &style,
        &port,
        vec![key(egui::Key::ArrowUp)],
    );
    assert_eq!(state.outline_scroll_offset(1, "outline"), 22.0);
}

#[test]
fn unrelated_accesskit_request_is_not_consumed_by_the_outline_scroll() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let style = TextCommandSurfaceStyle::standard().expect("style");
    let active = std::rc::Rc::new(std::cell::Cell::new(true));
    let port = NavigationPort::new(&active, Port);
    let entries = (0..3)
        .map(|index| NavigationEntry::new(format!("entry-{index}"), "entry", "outline entry"))
        .collect::<Vec<_>>();
    let mut state = PreviewPanelState::default();
    let (output, _, _) = show_frame(&context, &entries, &mut state, &style, &port, Vec::new());
    let node = outline_scroll_node(&output);

    let _ = show_frame(
        &context,
        &entries,
        &mut state,
        &style,
        &port,
        vec![scroll_request(node, egui::accesskit::Action::Click)],
    );
    assert!(context.input(|input| input.raw.events.iter().any(|event| {
        matches!(
            event,
            egui::Event::AccessKitActionRequest(request)
                if request.target_node == node && request.action == egui::accesskit::Action::Click
        )
    })));
}
