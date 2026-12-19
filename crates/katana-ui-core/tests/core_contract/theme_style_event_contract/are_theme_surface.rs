use super::*;

#[test]
fn runtime_window_surface_values_are_kuc_owned() {
    let window_id = WindowId::new("main");
    let command = WindowCommand::SetTitle {
        window_id: window_id.clone(),
        title: "KUC".to_string(),
    };
    let metrics = SurfaceMetrics::new(800.0, 600.0, 2.0, 192.0);
    let request = PaintRequest::new(window_id, metrics);

    assert_eq!(Some("KUC"), command.title());
    assert_eq!(1600.0, request.metrics().physical_width());
}

#[test]
fn window_manager_and_surface_requests_cover_public_lifecycle_accessors() {
    let mut manager = WindowManager::default();
    let config = WindowConfig::new("Preview");
    let id = manager.create(config);
    assert_eq!("window:Preview", id.as_str());
    assert_eq!(1, manager.windows().len());
    assert_eq!("Preview", manager.windows()[0].title);

    let set_size = WindowCommand::SetSize {
        window_id: id.clone(),
        size: WindowSize::new(640.0, 480.0),
    };
    assert_eq!(None, set_size.title());

    let metrics = SurfaceMetrics::new(640.0, 480.0, 1.5, 144.0);
    let tree = UiTree::new(Text::new("surface"));
    let request = PaintRequest::new(id.clone(), metrics).with_tree(tree.clone());
    assert_eq!(&id, request.window_id());
    assert_eq!(&tree, request.tree());
    assert_eq!(tree, request.into_tree());

    assert_eq!(FrameHandle::new("frame-1"), FrameHandle::new("frame-1"));
}

#[test]
fn theme_event_and_adapter_contract_are_serializable_models() {
    fn assert_serializable<T: serde::Serialize + for<'de> serde::Deserialize<'de>>() {}

    assert_serializable::<ThemeSnapshot>();
    assert_serializable::<ThemeId>();
    assert_serializable::<UiEvent>();
    assert_serializable::<CommandEvent>();
    assert_serializable::<RenderContext>();
    assert_serializable::<EventSink>();
    assert_serializable::<HostHandle>();
    assert_serializable::<AdapterExtension>();
}

#[test]
fn panel_theme_is_configurable_in_the_core_model() {
    let tree = UiTree::new(
        Panel::new("Storybook", PanelRegion::Root, ThemeSnapshot::dark())
            .child(Text::new("Navigation"))
            .child(Button::new("Preview")),
    );

    assert_eq!(UiNodeKind::Panel, tree.root().kind());
    assert_eq!("dark", tree.root().props().theme_id);
    assert_eq!(2, tree.root().children().len());
}

#[test]
fn layout_models_keep_stable_dimensions() {
    let row = Row::new()
        .gap(Length::px(8.0))
        .align(Alignment::Center)
        .child(Text::new("A"));
    let column = Column::new().child(row);

    assert_eq!(1, column.children().len());
}

#[test]
fn text_and_align_center_are_core_building_blocks() {
    let tree = UiTree::new(AlignCenter::new().child(Text::new("日本語 Text 🔷").font_role("body")));

    assert_eq!(UiNodeKind::AlignCenter, tree.root().kind());
    assert_eq!(UiNodeKind::Text, tree.root().children()[0].kind());
    assert_eq!("body", tree.root().children()[0].props().font_role);
}

#[test]
fn theme_serialization_and_diff_are_stable() -> serde_json::Result<()> {
    let encoded = serde_json::to_string(&ThemeSnapshot::light())?;
    let decoded: ThemeSnapshot = serde_json::from_str(&encoded)?;
    let diff = decoded.diff(&ThemeSnapshot::dark());

    assert_eq!("light", decoded.id.as_str());
    assert_eq!(&["colors".to_string()], diff.changed_sections());
    Ok(())
}

#[test]
fn layout_and_render_model_serialize_as_neutral_tree() -> serde_json::Result<()> {
    let tree = UiTree::new(
        Row::new()
            .child(Text::new("Title"))
            .child(Button::new("Save").focusable(true)),
    );
    let encoded = serde_json::to_string(&tree)?;
    let decoded: UiTree = serde_json::from_str(&encoded)?;

    assert_eq!(UiNodeKind::Row, decoded.root().kind());
    assert_eq!(2, decoded.root().children().len());
    Ok(())
}

#[test]
fn event_serialization_and_ordering_are_neutral() -> serde_json::Result<()> {
    let target = UiNodeId::new("button");
    let event = UiEvent::Pointer(PointerEvent {
        target: target.clone(),
        x: 1.0,
        y: 2.0,
        kind: PointerEventKind::Down,
    });
    let encoded = serde_json::to_string(&event)?;
    let decoded: UiEvent = serde_json::from_str(&encoded)?;
    let route = EventRoute::bubble(target, vec![UiNodeId::new("root")], false);

    assert_eq!(event, decoded);
    assert_eq!("button", route.order()[0].as_str());
    assert_eq!("root", route.order()[1].as_str());
    Ok(())
}
