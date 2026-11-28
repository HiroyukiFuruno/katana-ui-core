#[path = "group_presentation/group_presentation_support.rs"]
mod group_presentation_support;
use group_presentation_support::{
    active_reveal_projection, click_primary, group_collapse_root, group_swatch_root,
    open_group_swatch_popup, render_compact_at_time,
};

#[test]
fn group_popup_swatch_uses_its_host_projected_color_and_forwards_recolor_once()
-> Result<(), Box<dyn std::error::Error>> {
    use super::super::tab_strip_proposal_port::TabStripProposalOperationClass;
    let forwarded = Rc::new(RefCell::new(Vec::new()));
    let mut root = group_swatch_root(Rc::clone(&forwarded))?;
    let context = context_for_test();
    context.enable_accesskit();
    let swatch = open_group_swatch_popup(&context, &mut root)?;
    assert!(context
        .layer_id_at(swatch.center())
        .is_some_and(|layer| layer.order == egui::Order::Foreground));
    click_primary(&context, &mut root, swatch.center())?;
    assert!(swatch.width() > 0.0 && swatch.height() > 0.0);
    assert_eq!(
        &[TabStripProposalOperationClass::RecolorGroup],
        forwarded.borrow().as_slice(),
        "same-frame recolor must take precedence over a pending rename proposal"
    );

    Ok(())
}

#[test]
fn tab_strip_group_header_forwards_collapse_without_locally_changing_its_presentation()
-> Result<(), Box<dyn std::error::Error>> {
    let forwarded = Rc::new(RefCell::new(Vec::new()));
    let mut root = group_collapse_root(Rc::clone(&forwarded))?;

    let context = context_for_test();
    let initial = render(&context, &mut root)?;
    let group_header = egui::pos2(TAB_STRIP_POINTER_X, TAB_STRIP_POINTER_Y);
    click_primary(&context, &mut root, group_header)?;
    let released = render(&context, &mut root)?;

    assert_eq!(vec![true], *forwarded.borrow());
    assert_eq!(
        initial.evidence_composite.pixel_hash, released.evidence_composite.pixel_hash,
        "a group-collapse proposal cannot mutate retained presentation before host republish"
    );

    Ok(())
}

#[test]
fn tab_strip_active_reveal_changes_only_retained_scroll_artifact()
-> Result<(), Box<dyn std::error::Error>> {
    let mut root = EguiTextCommandSurfaceRoot::with_identity(
        "tab-strip-active-reveal-root",
        EguiTextCommandSurface::new(EguiTextSurfaceForTest::surface()),
    )?;
    root.attach_tab_strip(TabStripProjectionLease::new(active_reveal_projection(
        false,
    )))?;
    let context = context_for_test();
    let before = render_compact_at_time(&context, &mut root, 1.0)?;

    root.attach_tab_strip(TabStripProjectionLease::new(active_reveal_projection(true)))?;
    let revealed = render_compact_at_time(&context, &mut root, 2.0)?;
    let settled = render_compact_at_time(&context, &mut root, 3.0)?;
    let visible = render_compact_at_time(&context, &mut root, 4.0)?;

    assert_ne!(
        before.evidence_composite.pixel_hash, visible.evidence_composite.pixel_hash,
        "active reveal must move the clipped retained tab artifact under constrained width"
    );
    assert!(
        revealed.evidence_composite.non_transparent_pixel_count > 0
            && settled.evidence_composite.non_transparent_pixel_count > 0
            && visible.evidence_composite.non_transparent_pixel_count > 0
    );

    Ok(())
}
