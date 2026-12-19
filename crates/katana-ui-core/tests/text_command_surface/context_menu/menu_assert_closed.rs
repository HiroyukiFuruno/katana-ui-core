use super::*;

pub(super) fn assert_invalid_menu_icon_fails_closed() -> Result<(), Box<dyn std::error::Error>> {
    let context = egui::Context::default();
    let mut adapter = EguiTextCommandSurfaceAdapter::with_text_raster_config(
        katana_ui_core::text_raster::PlatformTextRasterConfig::default(),
    )
    .expect("text command adapter");
    let mut surface = EguiTextCommandSurface::new(fixtures::text_surface_fixture());
    let mut invalid_menu = menu_presentation(true);
    invalid_menu.items[0].icon = Some(UiIconProps::new("not-an-svg"));
    let presentation = controlled_presentation(&surface, invalid_menu);
    assert!(surface.synchronize_presentation(presentation));
    let style = harness::style();
    let (_, initial) =
        harness::run_frame(&context, &mut adapter, &mut surface, &style, Vec::new())?;
    let point = egui::pos2(
        initial.text.record.frame.content_bounds.x as f32 + 12.0,
        initial.text.record.frame.content_bounds.y as f32 + 8.0,
    );
    let pressed = harness::run_frame(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        vec![harness::secondary_button(point, true)],
    );
    if pressed.is_err() {
        return Ok(());
    }
    let released = harness::run_frame(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        vec![harness::secondary_button(point, false)],
    );
    assert!(released.is_err(), "invalid menu icon must fail closed");
    Ok(())
}

pub(super) fn assert_root_clamps_measured_menu() -> Result<(), Box<dyn std::error::Error>> {
    let context = egui::Context::default();
    let mut adapter = EguiTextCommandSurfaceAdapter::with_text_raster_config(
        katana_ui_core::text_raster::PlatformTextRasterConfig::default(),
    )
    .expect("text command adapter");
    let mut surface = EguiTextCommandSurface::new(fixtures::text_surface_fixture());
    let presentation = controlled_presentation(&surface, menu_presentation(true));
    assert!(surface.synchronize_presentation(presentation));
    let style = harness::style();
    let screen = egui::vec2(960.0, 220.0);
    let (_, initial) = harness::run_frame_sized(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        screen,
        Vec::new(),
    )?;
    assert_menu_closed(&initial)?;
    let pointer = egui::pos2(
        initial
            .text
            .record
            .frame
            .content_bounds
            .x
            .saturating_add_unsigned(initial.text.record.frame.content_bounds.width)
            .saturating_sub(2) as f32,
        initial.text.record.frame.content_bounds.y as f32 + 8.0,
    );
    let _ = harness::run_frame_sized(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        screen,
        vec![harness::secondary_button(pointer, true)],
    )?;
    let (_, opened) = harness::run_frame_sized(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        screen,
        vec![harness::secondary_button(pointer, false)],
    )?;
    assert_context_menu_opened(&opened)?;
    let menu = context_menu_record(&opened);
    assert!(menu.bounds.width <= menu.viewport_bounds.width);
    assert!(menu.bounds.height <= menu.viewport_bounds.height);
    Ok(())
}

pub(super) fn menu_presentation(visible: bool) -> ContextMenuPresentation {
    ContextMenuPresentation {
        visible,
        items: vec![
            ContextMenuPresentationItem {
                kind: ContextMenuItemKind::Submenu,
                ..ContextMenuPresentationItem::action("format", "整形 ⭐️")
                    .child(ContextMenuPresentationItem::action("nested", "入れ子 ⭐️"))
            },
            ContextMenuPresentationItem {
                id: "disabled".to_string(),
                label: "利用不可".to_string(),
                accessibility_label: "利用不可".to_string(),
                icon: None,
                enabled: false,
                checked: false,
                kind: ContextMenuItemKind::Action,
                children: Vec::new(),
            },
        ],
    }
}

pub(super) fn assert_menu_closed(
    output: &EguiTextCommandSurfaceOutput,
) -> Result<(), Box<dyn std::error::Error>> {
    assert!(context_menu_output(output).record.is_none());
    assert!(context_menu_output(output).artifact.is_none());
    assert!(
        !output
            .artifact_order()
            .contains(&EguiTextCommandSurfaceChild::ContextMenu)
    );
    let plans = output.artifact_paint_plans()?;
    assert_eq!(plans.len(), output.artifact_order().len());
    Ok(())
}

pub(super) fn assert_context_menu_closed(
    output: &EguiTextCommandSurfaceOutput,
) -> Result<(), Box<dyn std::error::Error>> {
    assert!(
        context_menu_output(output)
            .events
            .iter()
            .any(|event| { matches!(event, ContextMenuEvent::Closed { .. }) })
    );
    assert_menu_closed(output)?;
    Ok(())
}

pub(super) fn context_menu_output(
    output: &EguiTextCommandSurfaceOutput,
) -> &katana_ui_core::egui::context_menu::EguiContextMenuOutput {
    output
        .context_menu
        .as_ref()
        .expect("root context-menu output")
}
