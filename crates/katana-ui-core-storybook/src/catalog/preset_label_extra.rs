#[path = "preset_label_extra_layout.rs"]
mod preset_label_extra_layout;
#[path = "preset_label_extra_navigation.rs"]
mod preset_label_extra_navigation;
#[path = "preset_label_extra_overlays.rs"]
mod preset_label_extra_overlays;

pub(super) fn for_page(page: &str) -> Option<&'static [&'static str]> {
    preset_label_extra_navigation::for_page(page)
        .or_else(|| preset_label_extra_overlays::for_page(page))
        .or_else(|| preset_label_extra_layout::for_page(page))
        .or_else(|| super::preset_label_extra_feedback::for_page(page))
}
