use super::*;

pub(crate) fn run() -> Result<(), Box<dyn std::error::Error>> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiTextCommandSurfaceAdapter::with_text_raster_config(
        katana_ui_core::text_raster::PlatformTextRasterConfig::default(),
    )
    .expect("text command adapter");
    let mut surface = EguiTextCommandSurface::new(fixtures::text_surface_fixture());
    let presentation = controlled_presentation(&surface, menu_presentation(true));
    assert!(surface.synchronize_presentation(presentation.clone()));
    assert_eq!(
        surface.context_menu_presentation(),
        presentation.context_menu.as_ref()
    );

    let mut hidden = presentation.clone();
    hidden
        .context_menu
        .as_mut()
        .expect("controlled context menu")
        .visible = false;
    assert!(surface.synchronize_presentation(hidden));
    let (_, hidden_frame) = harness::run_frame(
        &context,
        &mut adapter,
        &mut surface,
        &harness::style(),
        Vec::new(),
    )?;
    assert_menu_closed(&hidden_frame)?;
    assert!(surface.synchronize_presentation(presentation));

    let style = harness::style();
    let (initial_full, initial) =
        harness::run_frame(&context, &mut adapter, &mut surface, &style, Vec::new())?;
    assert_menu_closed(&initial)?;
    let text_point = egui::pos2(
        initial.text.record.frame.content_bounds.x as f32 + 16.0,
        initial.text.record.frame.content_bounds.y as f32 + 12.0,
    );
    let _ = harness::run_frame(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        vec![harness::button(text_point, true)],
    )?;
    let (_, focused) = harness::run_frame(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        vec![harness::button(text_point, false)],
    )?;
    assert_focus_restored(&surface, &focused);

    let right_click = egui::pos2(
        initial.text.record.frame.content_bounds.x as f32 + 48.0,
        initial.text.record.frame.content_bounds.y as f32 + 8.0,
    );
    assert_menu_closed(&focused)?;
    let _ = harness::run_frame(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        vec![harness::secondary_button(right_click, true)],
    )?;
    let (pointer_full, pointer_open) = harness::run_frame(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        vec![harness::secondary_button(right_click, false)],
    )?;
    assert_context_menu_opened(&pointer_open)?;
    let pointer_menu = context_menu_record(&pointer_open);
    assert_eq!(
        pointer_menu.viewport_bounds,
        pointer_open.text.record.frame.viewport_bounds
    );
    assert_context_artifact(&pointer_open)?;
    assertions::assert_accesskit(&pointer_full, pointer_open.root_bounds, &["整形 ⭐️"], &[]);

    let disabled = pointer_menu
        .items
        .last()
        .expect("disabled context menu item");
    assert!(disabled.disabled);
    let disabled_point = center(disabled.bounds);
    let _ = harness::run_frame(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        vec![harness::button(disabled_point, true)],
    )?;
    let (_, disabled_release) = harness::run_frame(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        vec![harness::button(disabled_point, false)],
    )?;
    assert!(context_menu_output(&disabled_release).events.is_empty());

    let text_before_typeahead = surface.text().state().text_area.value.clone();
    let (_, typeahead) = harness::run_frame(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        vec![egui::Event::Text("整".to_string())],
    )?;
    assert!(context_menu_output(&typeahead).events.iter().any(|event| {
        matches!(event, ContextMenuEvent::TypeAheadMatched { prefix, .. } if prefix == "整")
    }));
    assert_eq!(
        surface.text().state().text_area.value,
        text_before_typeahead
    );
    let _ = harness::run_frame(&context, &mut adapter, &mut surface, &style, Vec::new())?;
    let _ = harness::run_frame(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        vec![harness::key(egui::Key::ArrowRight, false)],
    )?;
    let (_, nested) = harness::run_frame(&context, &mut adapter, &mut surface, &style, Vec::new())?;
    assert_eq!(context_menu_record(&nested).items[0].id, "nested");

    let (_, escaped) = harness::run_frame(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        vec![harness::key(egui::Key::Escape, false)],
    )?;
    assert_context_menu_closed(&escaped)?;
    let (_, escape_restored) =
        harness::run_frame(&context, &mut adapter, &mut surface, &style, Vec::new())?;
    assert_focus_restored(&surface, &escape_restored);

    assert_menu_closed(&escape_restored)?;
    let (_, keyboard_open) = harness::run_frame(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        vec![harness::key(egui::Key::F10, true)],
    )?;
    assert_context_menu_opened(&keyboard_open)?;
    let outside = outside_point(&keyboard_open);
    let (_, outside_closed) = harness::run_frame(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        vec![harness::button(outside, true)],
    )?;
    assert_context_menu_closed(&outside_closed)?;
    let (_, outside_restored) =
        harness::run_frame(&context, &mut adapter, &mut surface, &style, Vec::new())?;
    assert_focus_restored(&surface, &outside_restored);

    assert_menu_closed(&outside_restored)?;
    let root_id = text_surface_accesskit_id(&initial_full)?;
    let (_, accesskit_open) = harness::run_frame(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::ShowContextMenu,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: root_id,
                data: None,
            },
        )],
    )?;
    assert_context_menu_opened(&accesskit_open)?;
    let (_, repeat) = harness::run_frame(&context, &mut adapter, &mut surface, &style, Vec::new())?;
    assert_eq!(
        assertions::composite_hash(&accesskit_open)?,
        assertions::composite_hash(&repeat)?
    );
    let hidden_open_menu = controlled_presentation(&surface, menu_presentation(false));
    assert!(surface.synchronize_presentation(hidden_open_menu));
    let (_, controlled_closed) =
        harness::run_frame(&context, &mut adapter, &mut surface, &style, Vec::new())?;
    assert_context_menu_closed(&controlled_closed)?;
    assert_invalid_menu_icon_fails_closed()?;
    assert_root_clamps_measured_menu()?;
    Ok(())
}
