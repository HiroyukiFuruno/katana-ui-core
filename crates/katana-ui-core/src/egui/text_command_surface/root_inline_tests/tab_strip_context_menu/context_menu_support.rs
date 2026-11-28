use super::*;
use crate::egui::text_command_surface::tab_strip_proposal_port::TabStripProposalOperationClass;
use crate::egui::text_command_surface::{
    TabStripContextMenuPresentation, TabStripCorrelation, TabStripGroupCapabilities,
    TabStripGroupDescriptor, TabStripGroupPopupPresentation, TabStripGroupTarget,
    TabStripMenuEntry, TabStripMenuOperation, TabStripProjection, TabStripProjectionLease,
    TabStripSwatchDescriptor, TabStripSwatchTarget, TabStripTabCapabilities, TabStripTabDescriptor,
    TabStripTabTarget, TabStripText,
};
use crate::molecule::RgbaColor;

pub(super) fn tab_context_menu_root(
    forwarded: Rc<RefCell<Vec<TabStripProposalOperationClass>>>,
) -> Result<EguiTextCommandSurfaceRoot, Box<dyn std::error::Error>> {
    let projection = TabStripProjection::new(
        1,
        TabStripCorrelation::from_opaque_bytes(b"tab-context-menu-correlation"),
    )
    .tab(
        TabStripTabDescriptor::new(
            TabStripTabTarget::from_opaque_bytes(b"tab-context-menu-target"),
            TabStripText::new("日本語 ⭐️"),
        )
        .capabilities(TabStripTabCapabilities::new().closeable(true))
        .context_menu(
            TabStripContextMenuPresentation::new().entry(TabStripMenuEntry::action(
                TabStripText::new("閉じる ⭐️"),
                TabStripText::new("閉じる ⭐️"),
                TabStripMenuOperation::RequestClose,
            )),
        ),
    );
    root_with_port("tab-strip-context-menu-root", projection, forwarded)
}

pub(super) fn group_popup_root(
    forwarded: Rc<RefCell<Vec<TabStripProposalOperationClass>>>,
    color: (u8, u8, u8, u8),
) -> Result<EguiTextCommandSurfaceRoot, Box<dyn std::error::Error>> {
    let descriptor = TabStripGroupDescriptor::new(
        TabStripGroupTarget::from_opaque_bytes(b"group-popup-target"),
        TabStripText::new("グループ ⭐️"),
    )
    .capabilities(
        TabStripGroupCapabilities::new()
            .menu_available(true)
            .recolorable(true)
            .renamable(true),
    )
    .swatch(
        TabStripSwatchDescriptor::new(
            TabStripSwatchTarget::from_opaque_bytes(b"group-popup-swatch"),
            RgbaColor::new(color.0, color.1, color.2, color.3),
        )
        .accessibility_label(TabStripText::new("黄色 ⭐️")),
    )
    .popup(
        TabStripGroupPopupPresentation::new()
            .rename_placeholder(TabStripText::new("グループ名 ⭐️")),
    );
    let projection = TabStripProjection::new(
        1,
        TabStripCorrelation::from_opaque_bytes(b"group-popup-correlation"),
    )
    .group(descriptor);
    root_with_port("tab-strip-group-popup-root", projection, forwarded)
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

pub(super) fn open_secondary_menu(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceRoot,
) -> Result<
    (
        egui::FullOutput,
        EguiTextCommandSurfaceRootOutput,
        EguiTextCommandSurfaceRootOutput,
    ),
    Box<dyn std::error::Error>,
> {
    let initial = render(context, root)?;
    let position = egui::pos2(TAB_STRIP_POINTER_X, TAB_STRIP_POINTER_Y);
    render_with_input(
        context,
        root,
        egui::RawInput {
            events: vec![secondary_pointer_button(position, true)],
            ..egui::RawInput::default()
        },
    )?;
    let _ = render_with_platform_output(
        context,
        root,
        egui::RawInput {
            events: vec![secondary_pointer_button(position, false)],
            ..egui::RawInput::default()
        },
    )?;
    let _ = render_with_platform_output(context, root, egui::RawInput::default())?;
    let (platform, opened) = render_with_platform_output(context, root, egui::RawInput::default())?;
    Ok((platform, initial, opened))
}

pub(super) fn enter_key(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceRoot,
) -> Result<EguiTextCommandSurfaceRootOutput, Box<dyn std::error::Error>> {
    Ok(render_with_input(
        context,
        root,
        egui::RawInput {
            events: vec![key_press(egui::Key::Enter)],
            ..egui::RawInput::default()
        },
    )?)
}

pub(super) fn ime_preedit(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceRoot,
    text: &str,
) -> Result<EguiTextCommandSurfaceRootOutput, Box<dyn std::error::Error>> {
    Ok(render_with_input(
        context,
        root,
        egui::RawInput {
            events: vec![egui::Event::Ime(egui::ImeEvent::Preedit {
                text: text.to_owned(),
                active_range_chars: None,
            })],
            ..egui::RawInput::default()
        },
    )?)
}

pub(super) fn ime_text(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceRoot,
    text: &str,
) -> Result<EguiTextCommandSurfaceRootOutput, Box<dyn std::error::Error>> {
    Ok(render_with_input(
        context,
        root,
        egui::RawInput {
            events: vec![egui::Event::Text(text.to_owned())],
            ..egui::RawInput::default()
        },
    )?)
}
