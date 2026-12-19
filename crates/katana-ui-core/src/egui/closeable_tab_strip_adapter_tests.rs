use super::CloseableTabStripAdapter;

use crate::molecule::structured::{
    CloseableTab, CloseableTabClosePresentation, CloseableTabGroup, CloseableTabStrip,
    CloseableTabStripEvent,
};

const SCREEN_SIZE: egui::Vec2 = egui::vec2(600.0, 100.0);

#[test]
fn real_egui_render_exposes_group_and_tab_widget_responses() {
    let context = egui::Context::default();
    let adapter = CloseableTabStripAdapter;
    let mut strip = CloseableTabStrip::new("tabs")
        .group(CloseableTabGroup::new("documents", "Documents"))
        .tab(CloseableTab::new("readme", "README").group_id("documents"))
        .tab(CloseableTab::new("notes", "Notes"));

    let rendered = run_frame(&context, &adapter, &mut strip, Vec::new());

    assert!(rendered.widget_rect().height() > 0.0);
    assert_eq!(rendered.group_rects().len(), 1);
    assert_eq!(rendered.group_rects()[0].0, "documents");
    assert_eq!(rendered.tab_rects().len(), 2);
    assert!(
        rendered
            .group_rects()
            .iter()
            .all(|(_, rect)| rect.height() > 0.0)
    );
    assert!(
        rendered
            .tab_rects()
            .iter()
            .all(|(_, rect)| rect.width() > 0.0)
    );
}

#[test]
fn real_egui_render_covers_each_tab_bucket_and_nested_group() {
    let context = egui::Context::default();
    let adapter = CloseableTabStripAdapter;
    let mut strip = CloseableTabStrip::new("tabs")
        .group(CloseableTabGroup::new("root", "Root"))
        .group(CloseableTabGroup::new("child", "Child").parent_group("root"))
        .tab(
            CloseableTab::new("pinned", "Pinned")
                .pinned(true)
                .dirty(true),
        )
        .tab(CloseableTab::new("root-tab", "Root tab").group_id("root"))
        .tab(CloseableTab::new("child-tab", "Child tab").group_id("child"))
        .tab(CloseableTab::new("unknown", "Unknown").group_id("missing"))
        .tab(CloseableTab::new("ungrouped", "Ungrouped"));

    let rendered = run_frame(&context, &adapter, &mut strip, Vec::new());
    let tab_ids = rendered
        .tab_rects()
        .iter()
        .map(|(tab_id, _)| tab_id.as_str())
        .collect::<Vec<_>>();
    let group_ids = rendered
        .group_rects()
        .iter()
        .map(|(group_id, _)| group_id.as_str())
        .collect::<Vec<_>>();

    assert_eq!(
        tab_ids,
        ["pinned", "root-tab", "child-tab", "unknown", "ungrouped"]
    );
    assert_eq!(group_ids, ["child", "root"]);
}

#[path = "closeable_tab_strip_adapter_tests/pointer_click_response.rs"]
mod pointer_click_response;
use pointer_click_response::run_frame;
