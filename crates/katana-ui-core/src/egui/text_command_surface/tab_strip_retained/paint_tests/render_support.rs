use super::*;

pub(super) fn expanded_group() -> TabStripGroupDescriptor {
    TabStripGroupDescriptor::new(
        TabStripGroupTarget::from_opaque_bytes(b"group-parent"),
        TabStripText::new("parent"),
    )
    .capabilities(
        TabStripGroupCapabilities::new()
            .accepts_tab_drop(true)
            .collapsible(false),
    )
    .tab(TabStripTabDescriptor::new(
        TabStripTabTarget::from_opaque_bytes(b"tab-child"),
        TabStripText::new("child"),
    ))
    .group(
        TabStripGroupDescriptor::new(
            TabStripGroupTarget::from_opaque_bytes(b"group-child"),
            TabStripText::new("nested"),
        )
        .capabilities(
            TabStripGroupCapabilities::new()
                .accepts_tab_drop(true)
                .collapsible(false),
        )
        .tab(TabStripTabDescriptor::new(
            TabStripTabTarget::from_opaque_bytes(b"tab-grand"),
            TabStripText::new("grand"),
        )),
    )
}

pub(super) fn render_icon_control_pair(
    context: &egui::Context,
    state: &mut TabStripRetainedState,
    bounds: egui::Rect,
    x: &mut f32,
    operations: &mut Vec<TabStripPaintOperation>,
) {
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        let enabled_presentation =
            crate::egui::text_command_surface::TabStripControlPresentation::new(
                TabStripText::new("next"),
                TabStripText::new("next"),
            );
        let disabled_presentation =
            crate::egui::text_command_surface::TabStripControlPresentation::new(
                TabStripText::new("next"),
                TabStripText::new("next"),
            );
        state
            .render_icon_control(
                ui,
                TabStripIconControl {
                    icon: TabStripIcon::Next,
                    presentation: &enabled_presentation,
                    enabled: true,
                    path: "icon-enabled",
                },
                x,
                bounds,
                operations,
            )
            .expect("enabled icon control should render");
        state
            .render_icon_control(
                ui,
                TabStripIconControl {
                    icon: TabStripIcon::Next,
                    presentation: &disabled_presentation,
                    enabled: false,
                    path: "icon-disabled",
                },
                x,
                bounds,
                operations,
            )
            .expect("disabled icon control should render");
    });
    output.textures_delta.clear();
}

pub(super) fn render_tab_frame(
    context: &egui::Context,
    state: &mut TabStripRetainedState,
    tab: &TabStripTabDescriptor,
    path: &str,
    x: &mut f32,
    operations: &mut Vec<TabStripPaintOperation>,
    reveal: &mut bool,
) {
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        state
            .render_tab(
                ui,
                tab,
                path.to_string(),
                x,
                ui.available_rect_before_wrap(),
                operations,
                reveal,
            )
            .expect("tab frame should render");
    });
    output.textures_delta.clear();
}

pub(super) fn trailing_control_tab(closeable: bool) -> TabStripTabDescriptor {
    TabStripTabDescriptor::new(
        TabStripTabTarget::from_opaque_bytes(b"tab-control"),
        TabStripText::new("tab"),
    )
    .capabilities(TabStripTabCapabilities::new().closeable(closeable))
    .trailing_control(
        crate::egui::text_command_surface::TabStripControlPresentation::new(
            TabStripText::new("close"),
            TabStripText::new("close"),
        ),
    )
}
