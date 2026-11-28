#[path = "preset_labels_content.rs"]
mod preset_labels_content;
#[path = "preset_labels_controls.rs"]
mod preset_labels_controls;
#[path = "preset_labels_core.rs"]
mod preset_labels_core;
#[path = "preset_labels_entries.rs"]
mod preset_labels_entries;

pub(crate) struct StoryPresetLabels;

impl StoryPresetLabels {
    pub(crate) fn for_page(page: &str) -> &'static [&'static str] {
        preset_labels_core::for_page(page)
            .or_else(|| preset_labels_controls::for_page(page))
            .or_else(|| preset_labels_entries::for_page(page))
            .or_else(|| preset_labels_content::for_page(page))
            .or_else(|| super::preset_label_extra::for_page(page))
            .unwrap_or(&["overview", "operate", "edge case", "theme view"])
    }
}

#[cfg(test)]
mod tests {
    use super::StoryPresetLabels;
    use crate::requirements::StoryRequirements;
    use std::collections::BTreeSet;

    const GENERIC_LABELS: &[&str] = &["default", "interactive", "edge", "theme"];

    #[test]
    fn required_pages_have_component_specific_preset_labels() {
        for page in StoryRequirements::required_pages() {
            let labels = StoryPresetLabels::for_page(page);
            let unique: BTreeSet<&str> = labels.iter().copied().collect();
            assert_eq!(labels.len(), unique.len(), "{page} has duplicate presets");
            assert!(
                labels.iter().all(|it| !it.is_empty()),
                "{page} has an empty preset label"
            );
            assert!(
                labels.iter().all(|it| !GENERIC_LABELS.contains(it)),
                "{page} still exposes generic preset labels: {labels:?}"
            );
        }
    }

    #[test]
    fn theme_tokens_presets_describe_token_surfaces() {
        assert_eq!(
            &[
                "dark palette",
                "light palette",
                "contrast surface",
                "accent override"
            ],
            StoryPresetLabels::for_page("theme-tokens")
        );
    }

    #[test]
    fn panel_presets_describe_actual_panel_controls() {
        assert_eq!(
            &[
                "active panel",
                "vertical scroll",
                "horizontal scroll",
                "scrollbar toggle",
                "nested panels"
            ],
            StoryPresetLabels::for_page("panel")
        );
    }
}
