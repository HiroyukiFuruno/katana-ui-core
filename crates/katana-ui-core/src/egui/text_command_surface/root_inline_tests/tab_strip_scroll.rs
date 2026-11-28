#[test]
fn tab_strip_manual_horizontal_scroll_changes_artifact_without_a_proposal()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::egui::text_command_surface::{
        TabStripCorrelation, TabStripProjection, TabStripProjectionLease, TabStripTabDescriptor,
        TabStripTabTarget, TabStripText,
    };

    let mut projection = TabStripProjection::new(
        1,
        TabStripCorrelation::from_opaque_bytes(b"manual-scroll-correlation"),
    );
    for index in 0..6 {
        projection = projection.tab(TabStripTabDescriptor::new(
            TabStripTabTarget::from_opaque_bytes(format!("tab-{index}").into_bytes()),
            TabStripText::new(format!("手動スクロール {index} ⭐️")),
        ));
    }
    let mut root = EguiTextCommandSurfaceRoot::with_identity(
        "tab-strip-manual-scroll-root",
        EguiTextCommandSurface::new(EguiTextSurfaceForTest::surface()),
    )?;
    root.attach_tab_strip(TabStripProjectionLease::new(projection))?;
    let context = context_for_test();
    let before = render_compact_frame_at_time(&context, &mut root, 1.0)?;
    let _ = scroll_tab_strip_horizontally(&context, &mut root)?;
    let visible = render_compact_frame_at_time(&context, &mut root, 3.0)?;

    assert_ne!(
        before.evidence_composite.pixel_hash, visible.evidence_composite.pixel_hash,
        "horizontal wheel input must change only the clipped retained tab artifact"
    );

    Ok(())
}
