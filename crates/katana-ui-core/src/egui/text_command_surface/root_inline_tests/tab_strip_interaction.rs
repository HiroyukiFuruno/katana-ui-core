#[test]
fn tab_strip_click_forwards_one_proposal_without_locally_accepting_presentation()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::egui::text_command_surface::{
        TabStripCorrelation, TabStripProjection, TabStripProjectionLease, TabStripTabCapabilities,
        TabStripTabDescriptor, TabStripTabTarget, TabStripText,
    };

    let count = Rc::new(Cell::new(0));
    let projection = TabStripProjection::new(
        1,
        TabStripCorrelation::from_opaque_bytes(b"root-test-correlation"),
    )
    .tab(
        TabStripTabDescriptor::new(
            TabStripTabTarget::from_opaque_bytes(b"root-test-tab"),
            TabStripText::new("日本語 ⭐️"),
        )
        .capabilities(TabStripTabCapabilities::new().selectable(true)),
    );
    let mut root = EguiTextCommandSurfaceRoot::with_identity(
        "tab-strip-root",
        EguiTextCommandSurface::new(EguiTextSurfaceForTest::surface()),
    )?;
    root.attach_tab_strip(
        TabStripProjectionLease::new(projection)
            .with_proposal_port(CountingTabStripPort(Rc::clone(&count))),
    )?;

    let context = context_for_test();
    let initial = render(&context, &mut root)?;
    let tab_center = egui::pos2(TAB_STRIP_POINTER_X, TAB_STRIP_POINTER_Y);
    let released = click_primary_action(&context, &mut root, tab_center)?;

    assert_eq!(1, count.get());
    assert_eq!(
        initial.evidence_composite.pixel_hash, released.evidence_composite.pixel_hash,
        "a proposal cannot mutate retained tab presentation before a newer host lease"
    );
    assert!(released.evidence_composite.non_transparent_pixel_count > 0);

    Ok(())
}

#[test]
fn tab_strip_drag_uses_physical_pointer_and_forwards_one_start_then_one_destination()
-> Result<(), Box<dyn std::error::Error>> {
    use super::super::tab_strip_proposal_port::TabStripProposalOperationClass;

    let forwarded = Rc::new(RefCell::new(Vec::new()));
    let mut root = drag_interaction_root(Rc::clone(&forwarded))?;
    let context = context_for_test();
    context.enable_accesskit();
    let (initial_platform, initial) =
        render_with_platform_output(&context, &mut root, egui::RawInput::default())?;
    let (_, source, _) = accesskit_button(&initial_platform, "source ⭐️")?;
    let (_, destination, _) = accesskit_button(&initial_platform, "destination ⭐️")?;
    let source_pointer = source.center();
    let destination_pointer = egui::pos2(destination.max.x - 2.0, destination.center().y);

    let dragging = start_tab_drag(&context, &mut root, source_pointer, destination_pointer)?;
    assert_ne!(
        initial.evidence_composite.pixel_hash, dragging.evidence_composite.pixel_hash,
        "an active drag must be visible in the root-owned artifact"
    );
    let _ = finish_tab_drag(&context, &mut root, destination_pointer)?;
    assert_eq!(
        [
            TabStripProposalOperationClass::StartDrag,
            TabStripProposalOperationClass::FinishDragAfter,
        ],
        forwarded.borrow().as_slice(),
        "a drag must be a single start proposal followed by one opaque destination proposal"
    );

    Ok(())
}

fn drag_interaction_root(
    forwarded: Rc<
        RefCell<Vec<super::super::tab_strip_proposal_port::TabStripProposalOperationClass>>,
    >,
) -> Result<EguiTextCommandSurfaceRoot, Box<dyn std::error::Error>> {
    use crate::egui::text_command_surface::{
        TabStripCorrelation, TabStripProjection, TabStripProjectionLease, TabStripTabCapabilities,
        TabStripTabDescriptor, TabStripTabTarget, TabStripText,
    };

    let projection = TabStripProjection::new(
        1,
        TabStripCorrelation::from_opaque_bytes(b"tab-drag-correlation"),
    )
    .tab(
        TabStripTabDescriptor::new(
            TabStripTabTarget::from_opaque_bytes(b"tab-drag-source"),
            TabStripText::new("source ⭐️"),
        )
        .capabilities(
            TabStripTabCapabilities::new()
                .selectable(true)
                .draggable(true),
        ),
    )
    .tab(
        TabStripTabDescriptor::new(
            TabStripTabTarget::from_opaque_bytes(b"tab-drag-destination"),
            TabStripText::new("destination ⭐️"),
        )
        .capabilities(
            TabStripTabCapabilities::new()
                .selectable(true)
                .accepts_tab_drop(true),
        ),
    );
    let mut root = EguiTextCommandSurfaceRoot::with_identity(
        "tab-strip-drag-root",
        EguiTextCommandSurface::new(EguiTextSurfaceForTest::surface()),
    )?;
    root.attach_tab_strip(
        TabStripProjectionLease::new(projection)
            .with_proposal_port(TrailingTabStripPort(forwarded)),
    )?;
    Ok(root)
}
