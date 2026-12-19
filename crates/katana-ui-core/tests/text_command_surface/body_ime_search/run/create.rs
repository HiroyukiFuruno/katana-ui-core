use super::selected_accesskit::assert_selected_accesskit;
use super::*;

pub(super) fn create() -> Result<RunHarness, Box<dyn std::error::Error>> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiTextCommandSurfaceAdapter::with_text_raster_config(
        katana_ui_core::text_raster::PlatformTextRasterConfig::default(),
    )
    .expect("text command adapter");
    let mut surface = EguiTextCommandSurface::new(fixtures::text_surface_fixture())
        .with_toolbar(fixtures::toolbar_fixture())
        .with_floating_toolbar(
            fixtures::floating_toolbar_fixture(),
            FloatingCommandToolbarVisibility::Closed,
        )
        .with_search_strip(fixtures::search_fixture(false));
    let initial_text = surface.text().state().text_area.value.clone();
    let style = harness::style();

    assert!(fixtures::script_line_height() > 0.0);

    let (initial_full, initial) =
        harness::run_frame(&context, &mut adapter, &mut surface, &style, Vec::new())?;
    assert_eq!(
        initial.artifact_order(),
        assertions::expected_artifact_order(&initial)
    );
    assertions::assert_artifact_output_contract(&initial)?;
    assert_eq!(
        initial.root_bounds,
        katana_ui_core::render_model::UiRect::new(
            0,
            0,
            fixtures::FRAME_WIDTH as u32,
            fixtures::FRAME_HEIGHT as u32
        )
    );
    assert!(
        initial
            .floating
            .as_ref()
            .and_then(|value| value.record.as_ref())
            .is_none()
    );
    assert!(
        initial
            .floating
            .as_ref()
            .and_then(|value| value.artifact.as_ref())
            .is_none()
    );
    assertions::assert_inside(
        initial.text.record.frame.surface_bounds,
        initial.root_bounds,
    );
    assertions::assert_inside(
        initial.toolbar.as_ref().expect("toolbar").record.bounds,
        initial.root_bounds,
    );
    assertions::assert_inside(
        initial.search.as_ref().expect("search").record.bounds,
        initial.root_bounds,
    );
    assertions::assert_accesskit(
        &initial_full,
        initial.root_bounds,
        &["TextSurface story", "太字", "検索", "置換"],
        &[],
    );

    let text_point = egui::pos2(
        initial.text.record.frame.content_bounds.x as f32 + 48.0,
        initial.text.record.frame.content_bounds.y as f32 + 8.0,
    );
    let _ = harness::run_frame(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        vec![harness::button(text_point, true)],
    )?;
    let _ = harness::run_frame(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        vec![harness::button(text_point, false)],
    )?;
    assert!(surface.text().state().text_area.focused);

    let _ = harness::run_frame(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        vec![egui::Event::Text("日本語 ⭐️".into())],
    )?;

    let before_preedit = surface.text().state().text_area.value.clone();
    let (_, preedit) = harness::run_frame(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        vec![egui::Event::Ime(egui::ImeEvent::Preedit {
            text: "かな".into(),
            active_range_chars: None,
        })],
    )?;
    assert!(preedit.text.record.frame.preedit.is_some());
    assert_eq!(surface.text().state().text_area.value, before_preedit);

    let _ = harness::run_frame(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        vec![egui::Event::Ime(egui::ImeEvent::Commit("⭐️".into()))],
    )?;
    assert!(surface.text().state().text_area.value.contains("⭐️"));

    let _ = harness::run_frame(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        vec![harness::key(egui::Key::ArrowRight, true)],
    )?;
    let (selected_full, selected) = harness::run_frame(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        vec![harness::key(egui::Key::ArrowRight, true)],
    )?;

    assert!(
        selected
            .floating
            .as_ref()
            .and_then(|value| value.record.as_ref())
            .is_some(),
        "selection must open floating toolbar"
    );
    assert!(
        selected
            .floating
            .as_ref()
            .and_then(|value| value.artifact.as_ref())
            .is_some()
    );
    let selected_floating = selected
        .floating
        .as_ref()
        .expect("selection must create a floating output");
    let selected_floating_record = selected_floating
        .record
        .as_ref()
        .expect("selection must create a floating record");
    let selected_anchor = selected_floating_record.anchor_bounds;
    let selected_panel = selected_floating_record.panel_bounds;
    let selected_floating_id = selected_floating_record.surface_id.clone();
    let selected_surface_id = selected.text.record.hit_target.clone();
    let selected_toolbar_action_id = selected
        .toolbar
        .as_ref()
        .expect("root toolbar")
        .record
        .actions[0]
        .action_id
        .clone();
    let selected_search_id = selected
        .search
        .as_ref()
        .expect("search strip")
        .record
        .query
        .hit_target
        .clone();
    assertions::assert_floating_within_root(&selected, selected.root_bounds);
    assertions::assert_artifact_output_contract(&selected)?;
    assert_selected_accesskit(&selected_full, &selected)?;

    Ok(RunHarness {
        context,
        adapter,
        surface,
        style,
        initial_text,
        initial,
        selected_anchor,
        selected_panel,
        selected_floating_id,
        selected_surface_id,
        selected_toolbar_action_id,
        selected_search_id,
        selected_trigger: None,
    })
}
