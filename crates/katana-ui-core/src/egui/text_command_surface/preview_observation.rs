use super::root::EguiTextCommandSurfaceRootOutput;

impl EguiTextCommandSurfaceRootOutput {
    /// プレビューの現在位置。スクロール構成を持たない場合も位置は0となる。
    #[must_use]
    pub fn preview_scroll_offset(&self) -> Option<f32> {
        self.preview_scroll_offset
    }
    #[must_use]
    pub fn preview_back_to_top_visible(&self) -> bool {
        self.preview_back_to_top_visible
    }
}
