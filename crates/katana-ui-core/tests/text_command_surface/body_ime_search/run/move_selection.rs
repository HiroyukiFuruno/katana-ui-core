use super::*;

pub(super) fn move_selection(self_: &mut RunHarness) -> Result<(), Box<dyn std::error::Error>> {
    let (moved_full, moved) = harness::run_frame(
        &self_.context,
        &mut self_.adapter,
        &mut self_.surface,
        &self_.style,
        vec![harness::key(egui::Key::ArrowRight, true)],
    )?;
    let moved_floating = moved
        .floating
        .as_ref()
        .expect("moved selection must retain floating output");
    let moved_floating_record = moved_floating
        .record
        .as_ref()
        .expect("moved selection must retain floating record");
    assert_ne!(self_.selected_anchor, moved_floating_record.anchor_bounds);
    assert_ne!(self_.selected_panel, moved_floating_record.panel_bounds);
    assert_eq!(self_.selected_floating_id, moved_floating_record.surface_id);
    assert_eq!(self_.selected_surface_id, moved.text.record.hit_target);
    assert_eq!(
        self_.selected_toolbar_action_id,
        moved
            .toolbar
            .as_ref()
            .expect("retained root toolbar")
            .record
            .actions[0]
            .action_id
    );
    assert_eq!(
        self_.selected_search_id,
        moved
            .search
            .as_ref()
            .expect("retained search strip")
            .record
            .query
            .hit_target
    );
    assert_eq!(
        moved_floating_record.anchor_bounds,
        moved_floating
            .artifact
            .as_ref()
            .expect("floating artifact")
            .record
            .anchor_bounds
    );
    assertions::assert_floating_within_root(&moved, moved.root_bounds);
    assertions::assert_accesskit(
        &moved_full,
        moved.root_bounds,
        &["同期太字", "検索", "置換", "選択コード"],
        &[],
    );
    self_.selected_trigger = Some(
        assertions::floating_dropdown_trigger(&moved)
            .expect("moved floating toolbar should expose a dropdown trigger"),
    );
    Ok(())
}
