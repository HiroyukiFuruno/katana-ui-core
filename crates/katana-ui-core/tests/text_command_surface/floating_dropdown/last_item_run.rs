use super::*;

pub(crate) fn last_item_run() -> Result<(), Box<dyn std::error::Error>> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiTextCommandSurfaceAdapter::with_text_raster_config(
        katana_ui_core::text_raster::PlatformTextRasterConfig::default(),
    )
    .expect("text command adapter");
    let mut surface = EguiTextCommandSurface::new(fixtures::text_surface_fixture())
        .with_floating_toolbar(
            fixtures::toolbar_fixture(),
            FloatingCommandToolbarVisibility::Closed,
        );
    let style = harness::style();
    let screen = egui::vec2(fixtures::FRAME_WIDTH, 960.0);

    let (_, initial) = harness::run_frame_sized(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        screen,
        Vec::new(),
    )?;
    let bounds = initial.text.record.frame.content_bounds;
    let text_point = egui::pos2(bounds.x as f32 + 48.0, bounds.y as f32 + 8.0);
    let _ = harness::run_frame_sized(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        screen,
        vec![harness::button(text_point, true)],
    )?;
    let _ = harness::run_frame_sized(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        screen,
        vec![harness::button(text_point, false)],
    )?;
    let _ = harness::run_frame_sized(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        screen,
        vec![egui::Event::Text("日本語 ⭐️".into())],
    )?;
    let (_, selected) = harness::run_frame_sized(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        screen,
        vec![harness::key(egui::Key::ArrowLeft, true)],
    )?;
    let trigger = selected
        .floating
        .as_ref()
        .and_then(|value| value.record.as_ref())
        .and_then(|record| {
            record
                .toolbar
                .actions
                .iter()
                .find(|action| action.action_id == "code-block")
                .and_then(|action| action.secondary_trigger_bounds)
        })
        .map(center)
        .expect("floating toolbar must expose the generic code dropdown trigger");

    let _ = harness::run_frame_sized(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        screen,
        vec![harness::button(trigger, true)],
    )?;
    let (opened_full, opened) = harness::run_frame_sized(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        screen,
        vec![harness::button(trigger, false)],
    )?;
    let dropdown = opened
        .floating
        .as_ref()
        .and_then(|value| value.record.as_ref())
        .and_then(|record| record.toolbar.dropdown.as_ref())
        .expect("17-item floating dropdown must render");
    assert_eq!(dropdown.items.len(), 17);
    let last = dropdown.items.last().expect("last visible dropdown item");
    assertions::assert_inside(last.bounds, opened.root_bounds);
    assert!(
        opened_full
            .platform_output
            .accesskit_update
            .as_ref()
            .is_some_and(|update| update
                .nodes
                .iter()
                .any(|(_, node)| node.label() == Some("候補 17 ⭐️"))),
        "AccessKit labels: {:?}",
        opened_full
            .platform_output
            .accesskit_update
            .as_ref()
            .map(|update| {
                update
                    .nodes
                    .iter()
                    .map(|(_, node)| (node.role(), node.label()))
                    .collect::<Vec<_>>()
            })
    );
    let last_point = center(last.bounds);

    let (_, press) = harness::run_frame_sized(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        screen,
        vec![harness::button(last_point, true)],
    )?;
    assert!(
        press
            .floating
            .as_ref()
            .and_then(|value| value.record.as_ref())
            .and_then(|record| record.toolbar.dropdown.as_ref())
            .is_some()
    );
    assert!(!press.floating.as_ref().is_some_and(|value| value.events.iter().any(|event| {
        matches!(event, katana_ui_core::molecule::command_chrome::FloatingCommandToolbarEvent::Closed { .. })
    })));

    let (_, release) = harness::run_frame_sized(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        screen,
        vec![harness::button(last_point, false)],
    )?;
    let activations = release.floating.as_ref().map_or(0, |value| {
        value
            .events
            .iter()
            .filter(|event| matches!(
                event,
                katana_ui_core::molecule::command_chrome::FloatingCommandToolbarEvent::Toolbar {
                    event: katana_ui_core::molecule::command_chrome::CommandChromeToolbarEvent::DropdownItemActivated {
                        action_id,
                        item_id,
                    },
                } if action_id.as_str() == "code-block" && item_id.as_str() == "code-17"
            ))
            .count()
    });
    assert_eq!(activations, 1);
    assert_eq!(
        release.artifact_order(),
        vec![
            katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceChild::Text,
            katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceChild::Floating,
        ]
    );
    let (_, settled) = harness::run_frame_sized(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        screen,
        Vec::new(),
    )?;
    let (_, repeat) = harness::run_frame_sized(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        screen,
        Vec::new(),
    )?;
    assert_eq!(
        assertions::composite_hash(&settled)?,
        assertions::composite_hash(&repeat)?
    );
    Ok(())
}
