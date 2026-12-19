use crate::DEFAULT_STORYBOOK_PAGE;

use crate::catalog::StoryExample;

use crate::requirements::StoryRequirements;

use katana_ui_core::render_model::UiNodeKind;

use super::coverage_markers;

use super::palette;

use super::render;

#[path = "coverage_types.rs"]
mod coverage_types;

pub use coverage_types::StorybookVisualCoverageReport;

const INITIAL_VISIBLE_STORIES: usize = 24;

fn is_navigation_renderer(kind: UiNodeKind) -> bool {
    matches!(
        kind,
        UiNodeKind::MenuButton
            | UiNodeKind::SearchBox
            | UiNodeKind::SearchControlStrip
            | UiNodeKind::SegmentedToggle
            | UiNodeKind::SelectionList
            | UiNodeKind::SideMenu
            | UiNodeKind::StatusBar
            | UiNodeKind::ShortcutCombo
            | UiNodeKind::ShortcutCheatsheet
            | UiNodeKind::SettingsList
            | UiNodeKind::CollapsiblePanel
            | UiNodeKind::VirtualizedList
            | UiNodeKind::VirtualizedTree
            | UiNodeKind::SkeletonCluster
            | UiNodeKind::MotionPrimitive
            | UiNodeKind::WindowControlButtonGroup
            | UiNodeKind::StartupStatePanel
            | UiNodeKind::Panel
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visual_coverage_summary_and_missing_catalog_are_reported() {
        let examples: Vec<StoryExample> = Vec::new();
        let report = visual_coverage_report(std::hint::black_box(&examples));

        assert_eq!(report.required_ui, report.missing_pages.len());
        assert!(report.summary().contains("required_ui="));
        assert!(report.summary().contains("legacy_preview_signatures="));
    }
}

#[path = "coverage/renderer.rs"]
mod renderer;
pub(super) use renderer::{has_dedicated_renderer, visual_coverage_report};
