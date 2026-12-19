use super::*;

pub(super) fn assert_open_accessibility_and_selection(
    open_full: &egui::FullOutput,
    open_output: &EguiTextCommandSurfaceOutput,
) -> ScenarioResult {
    assert!(
        open_output
            .text
            .events
            .iter()
            .any(|event| matches!(event, TextSurfaceEvent::SelectionChanged { .. })),
        "shift+arrow selection should emit selection change"
    );
    assert_ne!(
        open_output.text.record.frame.selection.range.anchor,
        open_output.text.record.frame.selection.range.focus
    );
    let open_floating = open_output
        .floating
        .as_ref()
        .ok_or(std::io::Error::other("floating output was absent"))?;
    assert!(open_floating.record.is_some());

    assertions::Assertions::assert_accesskit(
        open_full,
        open_output.root_bounds,
        &[
            "TextSurface story",
            "太字",
            "検索",
            "置換",
            "選択ツール",
            "選択コード",
        ],
        &[],
    )?;

    Ok(())
}

pub(super) fn assert_open_floating_artifact_contract(
    open_full: &egui::FullOutput,
    open_output: &EguiTextCommandSurfaceOutput,
) -> ScenarioResult {
    let open_floating = open_output
        .floating
        .as_ref()
        .ok_or(std::io::Error::other("floating output was absent"))?;
    assert!(open_floating.record.is_some());
    let floating_record = open_floating
        .record
        .as_ref()
        .ok_or(std::io::Error::other("floating record was absent"))?;
    assertions::Assertions::assert_inside(
        "floating",
        floating_record.toolbar.bounds,
        open_output.root_bounds,
    );
    assertions::Assertions::assert_inside(
        "floating panel",
        floating_record.panel_bounds,
        open_output.root_bounds,
    );
    let open_plans = open_output.artifact_paint_plans()?;
    assert_eq!(
        open_plans.len(),
        facts::FrameFacts::expected_plan_count(true)
    );
    assertions::Assertions::assert_artifact_output_contract(open_output)?;

    let opened = facts::FrameFacts::collect(open_full, open_output)?;
    assert_eq!(
        opened.artifact_plan_count,
        facts::FrameFacts::expected_plan_count(true)
    );
    assert_eq!(
        opened.artifact_order,
        facts::FrameFacts::expected_artifact_order(open_output)
    );
    assert_eq!(opened.artifact_order, open_output.artifact_order());
    assert!(
        opened
            .floating
            .is_some_and(|bounds| bounds == floating_record.toolbar.bounds)
    );
    assert!(
        opened
            .floating_panel
            .is_some_and(|bounds| bounds == floating_record.panel_bounds)
    );

    Ok(())
}

pub(super) fn assert_outside_click_closes_floating(
    context: &egui::Context,
    adapter: &mut EguiTextCommandSurfaceAdapter,
    surface: &mut EguiTextCommandSurface,
    style: &TextCommandSurfaceStyle,
) -> ScenarioResult {
    let outside = egui::pos2(
        command_chrome_fixture::FRAME_WIDTH - FRAME_BOUNDARY_OFFSET,
        command_chrome_fixture::FRAME_HEIGHT - FRAME_BOUNDARY_OFFSET,
    );
    let _ = harness::Harness::run_frame(
        context,
        adapter,
        surface,
        style,
        vec![harness::Harness::button(outside, true)],
    )?;
    let (outside_full, outside_closed) = harness::Harness::run_frame(
        context,
        adapter,
        surface,
        style,
        vec![harness::Harness::button(outside, false)],
    )?;
    let outside_floating = outside_closed
        .floating
        .as_ref()
        .ok_or(std::io::Error::other("floating output was absent"))?;
    assert!(outside_floating.record.is_none());
    assert_eq!(
        outside_closed.artifact_order(),
        facts::FrameFacts::expected_artifact_order(&outside_closed)
    );
    assertions::Assertions::assert_accesskit(
        &outside_full,
        outside_closed.root_bounds,
        &["TextSurface story", "太字", "検索", "置換"],
        &["floating"],
    )?;

    let hash_once = facts::FrameFacts::composite_hash(&outside_closed)?;
    let (_, repeat_output) =
        harness::Harness::run_frame(context, adapter, surface, style, Vec::new())?;
    assert_eq!(
        hash_once,
        facts::FrameFacts::composite_hash(&repeat_output)?
    );

    Ok(())
}
