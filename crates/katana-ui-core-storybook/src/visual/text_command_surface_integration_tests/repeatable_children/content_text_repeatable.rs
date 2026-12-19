use super::*;

pub(super) fn inside_text_content_point(
    text_bounds: katana_ui_core::render_model::UiRect,
) -> egui::Pos2 {
    egui::pos2(
        text_bounds.x as f32 + (text_bounds.width / 2).max(1) as f32,
        text_bounds.y as f32 + (text_bounds.height / 2).max(1) as f32,
    )
}

impl RepeatableChildrenScenario {
    pub(crate) fn run() -> ScenarioResult {
        assert_initial_fact_contract()?;
        narrow_search::assert_layout_is_inside_root()?;
        let context = egui::Context::default();
        context.enable_accesskit();
        let (mut adapter, mut surface, style) = surface_parts()?;
        focus_text_content(&context, &mut adapter, &mut surface, &style)?;
        let (open_full, open_output) =
            type_and_open_floating(&context, &mut adapter, &mut surface, &style)?;
        assert_open_accessibility_and_selection(&open_full, &open_output)?;
        assert_open_floating_artifact_contract(&open_full, &open_output)?;
        assert_open_frame_is_repeatable(
            &context,
            &mut adapter,
            &mut surface,
            &style,
            &open_output,
        )?;
        assert_outside_click_closes_floating(&context, &mut adapter, &mut surface, &style)
    }
}

pub(super) fn assert_initial_fact_contract() -> ScenarioResult {
    let first = harness::Harness::run_frame_for_fact(Vec::new())?;
    let second = harness::Harness::run_frame_for_fact(Vec::new())?;
    assert_eq!(first, second);
    let expected_root = katana_ui_core::render_model::UiRect::new(
        0,
        0,
        command_chrome_fixture::FRAME_WIDTH as u32,
        command_chrome_fixture::FRAME_HEIGHT as u32,
    );
    assert_eq!(first.root, expected_root);
    assertions::Assertions::assert_inside("text", first.text, first.root);
    assertions::Assertions::assert_inside("toolbar", first.toolbar, first.root);
    assertions::Assertions::assert_inside("search", first.search, first.root);
    assert_eq!(
        first.artifact_plan_count,
        facts::FrameFacts::expected_plan_count(false)
    );
    assert!(
        first
            .labels
            .iter()
            .any(|label| label == "TextSurface story")
    );
    assert!(first.labels.iter().any(|label| label.contains('⭐')));

    Ok(())
}

pub(super) fn surface_parts() -> ScenarioResult<(
    EguiTextCommandSurfaceAdapter,
    EguiTextCommandSurface,
    TextCommandSurfaceStyle,
)> {
    let adapter = EguiTextCommandSurfaceAdapter::with_text_raster_config(
        katana_ui_core::text_raster::PlatformTextRasterConfig::default(),
    )?;
    let surface = EguiTextCommandSurface::new(text_surface_fixture::text_surface_fixture())
        .with_toolbar(
            command_chrome_fixture::toolbar_fixture()
                .command_family(CommandChromeFamilyId::new("primary")),
        )
        .with_floating_toolbar(
            command_chrome_fixture::floating_toolbar_fixture()
                .command_family(CommandChromeFamilyId::new("floating")),
            katana_ui_core::molecule::command_chrome::FloatingCommandToolbarVisibility::Closed,
        )
        .with_search_strip(command_chrome_fixture::search_fixture(false));
    Ok((adapter, surface, harness::Harness::style()))
}

pub(super) fn focus_text_content(
    context: &egui::Context,
    adapter: &mut EguiTextCommandSurfaceAdapter,
    surface: &mut EguiTextCommandSurface,
    style: &TextCommandSurfaceStyle,
) -> ScenarioResult {
    let (_initial_full, initial_output) =
        harness::Harness::run_frame(context, adapter, surface, style, Vec::new())?;
    let text_point = inside_text_content_point(initial_output.text.record.frame.content_bounds);
    let (_press_full, _press_output) = harness::Harness::run_frame(
        context,
        adapter,
        surface,
        style,
        vec![harness::Harness::button(text_point, true)],
    )?;
    let _ = harness::Harness::run_frame(
        context,
        adapter,
        surface,
        style,
        vec![harness::Harness::button(text_point, false)],
    )?;
    Ok(())
}

pub(super) fn type_and_open_floating(
    context: &egui::Context,
    adapter: &mut EguiTextCommandSurfaceAdapter,
    surface: &mut EguiTextCommandSurface,
    style: &TextCommandSurfaceStyle,
) -> ScenarioResult<(egui::FullOutput, EguiTextCommandSurfaceOutput)> {
    let _ = harness::Harness::run_frame(
        context,
        adapter,
        surface,
        style,
        vec![egui::Event::Text("storybook storybook".into())],
    )?;
    harness::Harness::run_frame(
        context,
        adapter,
        surface,
        style,
        vec![harness::Harness::key(egui::Key::ArrowRight, true)],
    )
}

pub(super) fn assert_open_frame_is_repeatable(
    context: &egui::Context,
    adapter: &mut EguiTextCommandSurfaceAdapter,
    surface: &mut EguiTextCommandSurface,
    style: &TextCommandSurfaceStyle,
    open_output: &EguiTextCommandSurfaceOutput,
) -> ScenarioResult {
    let open_repeat = harness::Harness::run_frame(context, adapter, surface, style, Vec::new())?;
    assert_eq!(
        facts::FrameFacts::composite_hash(open_output)?,
        facts::FrameFacts::composite_hash(&open_repeat.1)?,
    );
    Ok(())
}
