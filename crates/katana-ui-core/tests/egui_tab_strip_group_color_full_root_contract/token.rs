use super::*;

pub(super) fn token(
    revision: u64,
) -> katana_ui_core::egui::text_command_surface::EguiTextCommandSurfacePresentationToken {
    let surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("group-colors").value("本文"),
        Vec::<UiTextSpan>::new(),
        TextSurfaceViewport::new(0, 0, 1280, 720),
    ));
    EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"group-colors-host",
        EguiTextCommandSurfacePresentation {
            text_state_id: Some(UiStateId::new("group-colors-text")),
            text: TextSurfacePresentation::from_props(surface.props()),
            toolbar: None,
            floating: None,
            search: None,
            context_menu: None,
        },
        TextCommandSurfaceStyle::standard().unwrap(),
    )
    .unwrap()
}

pub(super) fn output(
    context: &egui::Context,
    root: &mut katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot,
) -> egui::FullOutput {
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280.0, 720.0),
            )),
            ..Default::default()
        },
        |ui| {
            root.show(ui).unwrap();
        },
    );
    output.textures_delta.clear();
    output
}

pub(super) fn contains_fill(output: &egui::FullOutput, color: RgbaColor) -> bool {
    let expected =
        egui::Color32::from_rgba_unmultiplied(color.red, color.green, color.blue, color.alpha);
    output
        .shapes
        .iter()
        .any(|clipped| matches!(&clipped.shape, Shape::Rect(rect) if rect.fill == expected))
}

pub(super) fn colored_lease(
    revision: u64,
    groups: Vec<TabStripGroupDescriptor>,
) -> katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease {
    let projection = groups.into_iter().fold(
        TabStripProjection::new(
            revision,
            TabStripCorrelation::from_opaque_bytes(b"same-label-colors"),
        ),
        |projection, group| projection.group(group),
    );
    katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(
        token(revision),
        |_| Ok(None),
    )
    .with_tab_strip(TabStripProjectionLease::new(projection))
}

#[test]
fn public_full_root_paints_independent_expanded_collapsed_and_member_colors() {
    let expanded_marker = RgbaColor::new(221, 31, 47, 255);
    let expanded_background = RgbaColor::new(71, 23, 31, 255);
    let expanded_member = RgbaColor::new(99, 29, 37, 255);
    let collapsed_marker = RgbaColor::new(31, 121, 221, 255);
    let collapsed_background = RgbaColor::new(23, 43, 71, 255);

    let expanded = TabStripGroupDescriptor::new(
        TabStripGroupTarget::from_opaque_bytes(b"expanded"),
        TabStripText::new("Expanded"),
    )
    .capabilities(TabStripGroupCapabilities::new().collapsible(true))
    .color_presentation(TabStripGroupColorPresentation::new(
        expanded_marker,
        expanded_background,
        expanded_background,
        expanded_member,
    ))
    .tab(
        TabStripTabDescriptor::new(
            TabStripTabTarget::from_opaque_bytes(b"expanded-member"),
            TabStripText::new("Expanded member"),
        )
        .capabilities(TabStripTabCapabilities::new().selectable(true)),
    );
    let collapsed = TabStripGroupDescriptor::new(
        TabStripGroupTarget::from_opaque_bytes(b"collapsed"),
        TabStripText::new("Collapsed"),
    )
    .capabilities(
        TabStripGroupCapabilities::new()
            .collapsible(true)
            .collapsed(true),
    )
    .color_presentation(TabStripGroupColorPresentation::new(
        collapsed_marker,
        collapsed_background,
        collapsed_background,
        RgbaColor::new(29, 57, 99, 255),
    ))
    .tab(
        TabStripTabDescriptor::new(
            TabStripTabTarget::from_opaque_bytes(b"collapsed-member"),
            TabStripText::new("Collapsed member"),
        )
        .capabilities(TabStripTabCapabilities::new().selectable(true)),
    );

    let projection = TabStripProjection::new(
        1,
        TabStripCorrelation::from_opaque_bytes(b"group-colors-correlation"),
    )
    .group(expanded)
    .group(collapsed);
    let lease = TabStripProjectionLease::new(projection);
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(
            katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(
                token(1),
                |_| Ok(None),
            )
            .with_tab_strip(lease),
        )
        .unwrap();
    let output = output(&egui::Context::default(), &mut root);

    for color in [
        expanded_marker,
        expanded_background,
        expanded_member,
        collapsed_marker,
        collapsed_background,
    ] {
        assert!(
            contains_fill(&output, color),
            "missing rendered RGBA fill: {color:?}"
        );
    }
}
