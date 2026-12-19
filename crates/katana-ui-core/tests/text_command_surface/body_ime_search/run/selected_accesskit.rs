use super::*;

pub(super) fn assert_selected_accesskit(
    full: &egui::FullOutput,
    selected: &EguiTextCommandSurfaceOutput,
) -> Result<(), Box<dyn std::error::Error>> {
    assertions::assert_accesskit(
        full,
        selected.root_bounds,
        &[
            "TextSurface story",
            "太字",
            "検索",
            "置換",
            "選択コード",
            "選択ツール",
        ],
        &[],
    );
    Ok(())
}
