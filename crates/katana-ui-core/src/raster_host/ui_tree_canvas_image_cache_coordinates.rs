use super::super::ui_tree_canvas_types::RgbaSourceRect;

pub(super) fn cached_source_y(
    source: RgbaSourceRect,
    source_height: u32,
    target_height: usize,
) -> usize {
    if source.y <= 0.0 || source.height <= 0.0 {
        return 0;
    }
    (source.y * target_height as f32 / source_height.max(1) as f32)
        .round()
        .max(0.0) as usize
}
