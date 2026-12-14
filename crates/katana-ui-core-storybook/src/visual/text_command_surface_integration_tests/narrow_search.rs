use super::{assertions, harness, surface_parts};

type ScenarioResult<T = ()> = Result<T, Box<dyn std::error::Error>>;
const NARROW_FRAME_WIDTH: f32 = 250.0;
const DEFAULT_FRAME_WIDTH: f32 = 420.0;

pub(super) fn assert_layout_is_inside_root() -> ScenarioResult {
    for width in [NARROW_FRAME_WIDTH, DEFAULT_FRAME_WIDTH] {
        assert_layout_at_width(width)?;
    }
    Ok(())
}

fn assert_layout_at_width(frame_width: f32) -> ScenarioResult {
    const FRAME_HEIGHT: f32 = 1000.0;
    let context = egui::Context::default();
    let (mut adapter, mut surface, style) = surface_parts()?;
    let (_, output) = harness::Harness::run_frame_with_size(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        Vec::new(),
        frame_width,
        FRAME_HEIGHT,
    )?;
    let root = katana_ui_core::render_model::UiRect::new(
        0,
        0,
        frame_width as u32,
        FRAME_HEIGHT as u32,
    );
    let search = output
        .search
        .as_ref()
        .ok_or(std::io::Error::other("narrow search output was absent"))?;
    assertions::Assertions::assert_inside("narrow search", search.record.bounds, root);
    Ok(())
}
