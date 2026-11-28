use super::*;
use crate::egui::text_command_surface::tab_strip_proposal_port::TabStripProposalOperationClass;
use crate::egui::text_command_surface::{
    TabStripCorrelation, TabStripGroupCapabilities, TabStripGroupDescriptor, TabStripGroupTarget,
    TabStripProjection, TabStripProjectionLease, TabStripSurfaceCapabilities,
    TabStripTabCapabilities, TabStripTabDescriptor, TabStripTabTarget, TabStripText,
};

pub(super) fn assert_cancel_case(escape: bool) -> Result<(), Box<dyn std::error::Error>> {
    let forwarded = Rc::new(RefCell::new(Vec::new()));
    let mut root = cancel_root(escape, Rc::clone(&forwarded))?;
    let context = context_for_test();
    context.enable_accesskit();
    let (platform, _) =
        render_with_platform_output(&context, &mut root, egui::RawInput::default())?;
    let (_, source, _) = accesskit_button(&platform, "source ⭐️")?;
    let (_, rejected, _) = accesskit_button(&platform, "rejected ⭐️")?;
    let source = source.center();
    let rejected = rejected.center();
    start_tab_drag(&context, &mut root, source, rejected)?;
    finish_cancel_drag(&context, &mut root, rejected, escape)?;
    assert_eq!(
        [
            TabStripProposalOperationClass::StartDrag,
            TabStripProposalOperationClass::CancelDrag
        ],
        forwarded.borrow().as_slice(),
        "escape and a non-accepting destination must both cancel without a fallback reorder"
    );
    Ok(())
}

pub(super) fn assert_destination_case(
    group_destination: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let forwarded = Rc::new(RefCell::new(Vec::new()));
    let mut root = destination_root(group_destination, Rc::clone(&forwarded))?;
    let context = context_for_test();
    context.enable_accesskit();
    let (platform, _) =
        render_with_platform_output(&context, &mut root, egui::RawInput::default())?;
    let (_, source, _) = accesskit_button(&platform, "source ⭐️")?;
    let destination = destination_point(&platform, group_destination, source.center().y)?;
    start_tab_drag(&context, &mut root, source.center(), destination)?;
    finish_tab_drag(&context, &mut root, destination)?;
    let expected = if group_destination {
        TabStripProposalOperationClass::FinishDragInGroup
    } else {
        TabStripProposalOperationClass::FinishDragAtEnd
    };
    assert_eq!(
        [TabStripProposalOperationClass::StartDrag, expected],
        forwarded.borrow().as_slice(),
        "the renderer must only use the destination capability projected by the host"
    );
    Ok(())
}

fn cancel_root(
    escape: bool,
    forwarded: Rc<RefCell<Vec<TabStripProposalOperationClass>>>,
) -> Result<EguiTextCommandSurfaceRoot, Box<dyn std::error::Error>> {
    let projection = TabStripProjection::new(
        1,
        TabStripCorrelation::from_opaque_bytes(b"tab-drag-cancel-correlation"),
    )
    .tab(
        TabStripTabDescriptor::new(
            TabStripTabTarget::from_opaque_bytes(b"tab-drag-cancel-source"),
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
            TabStripTabTarget::from_opaque_bytes(b"tab-drag-rejected-destination"),
            TabStripText::new("rejected ⭐️"),
        )
        .capabilities(TabStripTabCapabilities::new().selectable(true)),
    );
    root_with_port(
        &format!("tab-strip-drag-cancel-root-{escape}"),
        projection,
        forwarded,
    )
}

fn destination_root(
    group_destination: bool,
    forwarded: Rc<RefCell<Vec<TabStripProposalOperationClass>>>,
) -> Result<EguiTextCommandSurfaceRoot, Box<dyn std::error::Error>> {
    let case = if group_destination { "group" } else { "end" };
    let mut projection = TabStripProjection::new(
        1,
        TabStripCorrelation::from_opaque_bytes(format!("tab-drag-{case}-correlation")),
    )
    .tab(
        TabStripTabDescriptor::new(
            TabStripTabTarget::from_opaque_bytes(format!("tab-drag-{case}-source")),
            TabStripText::new("source ⭐️"),
        )
        .capabilities(
            TabStripTabCapabilities::new()
                .selectable(true)
                .draggable(true),
        ),
    );
    projection = if group_destination {
        projection.group(
            TabStripGroupDescriptor::new(
                TabStripGroupTarget::from_opaque_bytes(b"tab-drag-group-destination"),
                TabStripText::new("group ⭐️"),
            )
            .capabilities(
                TabStripGroupCapabilities::new()
                    .collapsible(true)
                    .accepts_tab_drop(true),
            ),
        )
    } else {
        projection.capabilities(TabStripSurfaceCapabilities::new().tab_drop_at_end_available(true))
    };
    root_with_port(
        &format!("tab-strip-drag-{case}-root"),
        projection,
        forwarded,
    )
}

fn root_with_port(
    identity: &str,
    projection: TabStripProjection,
    forwarded: Rc<RefCell<Vec<TabStripProposalOperationClass>>>,
) -> Result<EguiTextCommandSurfaceRoot, Box<dyn std::error::Error>> {
    let mut root = EguiTextCommandSurfaceRoot::with_identity(
        identity,
        EguiTextCommandSurface::new(EguiTextSurfaceForTest::surface()),
    )?;
    root.attach_tab_strip(
        TabStripProjectionLease::new(projection)
            .with_proposal_port(TrailingTabStripPort(forwarded)),
    )?;
    Ok(root)
}

fn destination_point(
    platform: &egui::FullOutput,
    group_destination: bool,
    source_y: f32,
) -> Result<egui::Pos2, Box<dyn std::error::Error>> {
    if group_destination {
        Ok(accesskit_button(platform, "group ⭐️")?.1.center())
    } else {
        Ok(egui::pos2(TAB_DRAG_END_X, source_y))
    }
}

fn finish_cancel_drag(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceRoot,
    rejected: egui::Pos2,
    escape: bool,
) -> Result<EguiTextCommandSurfaceRootOutput, Box<dyn std::error::Error>> {
    let end_event = if escape {
        key_press(egui::Key::Escape)
    } else {
        pointer_button(rejected, false)
    };
    Ok(render_with_input(
        context,
        root,
        egui::RawInput {
            events: vec![egui::Event::PointerMoved(rejected), end_event],
            ..egui::RawInput::default()
        },
    )?)
}
