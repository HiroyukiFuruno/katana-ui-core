use super::*;
use crate::egui::text_command_surface::tab_strip_proposal_port::TabStripProposalOperationClass;
use crate::egui::text_command_surface::{
    TabStripCorrelation, TabStripGroupCapabilities, TabStripGroupDescriptor,
    TabStripGroupPopupPresentation, TabStripGroupTarget, TabStripProjection,
    TabStripProjectionLease, TabStripScrollPresentation, TabStripSwatchDescriptor,
    TabStripSwatchTarget, TabStripTabCapabilities, TabStripTabDescriptor, TabStripTabTarget,
    TabStripText,
};
use crate::molecule::RgbaColor;

const SWATCH_RED: u8 = 17;
const SWATCH_GREEN: u8 = 177;
const SWATCH_BLUE: u8 = 127;
const SWATCH_ALPHA: u8 = 255;
const ACTIVE_TAB_COUNT: usize = 6;
const ACTIVE_TAB_INDEX: usize = ACTIVE_TAB_COUNT - 1;

pub(super) fn group_swatch_root(
    forwarded: Rc<RefCell<Vec<TabStripProposalOperationClass>>>,
) -> Result<EguiTextCommandSurfaceRoot, Box<dyn std::error::Error>> {
    let projection = TabStripProjection::new(
        1,
        TabStripCorrelation::from_opaque_bytes(b"group-swatch-correlation"),
    )
    .group(group_descriptor(
        "group-swatch-target",
        "色 ⭐️",
        "緑 ⭐️",
        "色のグループ ⭐️",
        RgbaColor::new(SWATCH_RED, SWATCH_GREEN, SWATCH_BLUE, SWATCH_ALPHA),
    ));
    root_with_trailing_port("tab-strip-group-swatch-root", projection, forwarded)
}

pub(super) fn group_collapse_root(
    forwarded: Rc<RefCell<Vec<bool>>>,
) -> Result<EguiTextCommandSurfaceRoot, Box<dyn std::error::Error>> {
    let projection = TabStripProjection::new(
        1,
        TabStripCorrelation::from_opaque_bytes(b"group-collapse-correlation"),
    )
    .group(
        TabStripGroupDescriptor::new(
            TabStripGroupTarget::from_opaque_bytes(b"group"),
            TabStripText::new("グループ ⭐️"),
        )
        .capabilities(TabStripGroupCapabilities::new().collapsible(true)),
    );
    let mut root = EguiTextCommandSurfaceRoot::with_identity(
        "tab-strip-group-collapse-root",
        EguiTextCommandSurface::new(EguiTextSurfaceForTest::surface()),
    )?;
    root.attach_tab_strip(
        TabStripProjectionLease::new(projection)
            .with_proposal_port(GroupCollapseTabStripPort(forwarded)),
    )?;
    Ok(root)
}

fn group_descriptor(
    target: &str,
    label: &str,
    swatch_label: &str,
    placeholder: &str,
    color: RgbaColor,
) -> TabStripGroupDescriptor {
    TabStripGroupDescriptor::new(
        TabStripGroupTarget::from_opaque_bytes(target.as_bytes()),
        TabStripText::new(label),
    )
    .capabilities(
        TabStripGroupCapabilities::new()
            .menu_available(true)
            .recolorable(true)
            .renamable(true),
    )
    .swatch(
        TabStripSwatchDescriptor::new(
            TabStripSwatchTarget::from_opaque_bytes(target.as_bytes()),
            color,
        )
        .accessibility_label(TabStripText::new(swatch_label)),
    )
    .popup(TabStripGroupPopupPresentation::new().rename_placeholder(TabStripText::new(placeholder)))
}

fn root_with_trailing_port(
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

pub(super) fn open_group_swatch_popup(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceRoot,
) -> Result<egui::Rect, Box<dyn std::error::Error>> {
    let platform = open_group_popup(context, root)?;
    Ok(accesskit_button(&platform, "緑 ⭐️")?.1)
}

pub(super) fn open_group_popup(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceRoot,
) -> Result<egui::FullOutput, Box<dyn std::error::Error>> {
    render(context, root)?;
    let header = egui::pos2(TAB_STRIP_POINTER_X, TAB_STRIP_POINTER_Y);
    render_with_input(
        context,
        root,
        egui::RawInput {
            events: vec![secondary_pointer_button(header, true)],
            ..egui::RawInput::default()
        },
    )?;
    let _ = render_with_platform_output(
        context,
        root,
        egui::RawInput {
            events: vec![secondary_pointer_button(header, false)],
            ..egui::RawInput::default()
        },
    )?;
    let _ = render_with_platform_output(context, root, egui::RawInput::default())?;
    Ok(render_with_platform_output(context, root, egui::RawInput::default())?.0)
}

pub(super) fn click_primary(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceRoot,
    position: egui::Pos2,
) -> Result<(), Box<dyn std::error::Error>> {
    for pressed in [true, false] {
        render_with_input(
            context,
            root,
            egui::RawInput {
                events: vec![
                    egui::Event::PointerMoved(position),
                    pointer_button(position, pressed),
                ],
                ..egui::RawInput::default()
            },
        )?;
    }
    Ok(())
}

pub(super) fn active_reveal_projection(reveal_active: bool) -> TabStripProjection {
    let mut projection = TabStripProjection::new(
        1,
        TabStripCorrelation::from_opaque_bytes(b"active-reveal-correlation"),
    )
    .scroll_presentation(TabStripScrollPresentation::new().request_active_reveal(reveal_active));
    for index in 0..ACTIVE_TAB_COUNT {
        projection = projection.tab(
            TabStripTabDescriptor::new(
                TabStripTabTarget::from_opaque_bytes(format!("tab-{index}").into_bytes()),
                TabStripText::new(format!("長いタブ {index} ⭐️")),
            )
            .capabilities(TabStripTabCapabilities::new().active(index == ACTIVE_TAB_INDEX)),
        );
    }
    projection
}

pub(super) fn render_compact_at_time(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceRoot,
    time: f64,
) -> Result<EguiTextCommandSurfaceRootOutput, Box<dyn std::error::Error>> {
    Ok(render_with_input_at_size(
        context,
        root,
        egui::RawInput {
            time: Some(time),
            ..egui::RawInput::default()
        },
        egui::vec2(COMPACT_ROOT_WIDTH, ROOT_FRAME_HEIGHT),
    )?)
}
