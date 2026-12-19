use super::*;

pub(super) fn token()
-> katana_ui_core::egui::text_command_surface::EguiTextCommandSurfacePresentationToken {
    let surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("mixed-order").value("host"),
        Vec::<UiTextSpan>::new(),
        TextSurfaceViewport::new(0, 0, 1280, 720),
    ));
    let presentation = EguiTextCommandSurfacePresentation {
        text_state_id: Some(UiStateId::new("mixed-order-text")),
        text: TextSurfacePresentation::from_props(surface.props()),
        toolbar: None,
        floating: None,
        search: None,
        context_menu: None,
    };
    EguiTextCommandSurfaceHostProjectionEncoder::token(
        1,
        b"mixed-order-host",
        presentation,
        TextCommandSurfaceStyle::standard().unwrap(),
    )
    .unwrap()
}

#[test]
fn public_mixed_root_projection_keeps_host_occurrence_order() {
    let projection = TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"order"))
        .tab(
            TabStripTabDescriptor::new(
                TabStripTabTarget::from_opaque_bytes(b"p"),
                TabStripText::new("P"),
            )
            .capabilities(TabStripTabCapabilities::new().selectable(true)),
        )
        .group(
            TabStripGroupDescriptor::new(
                TabStripGroupTarget::from_opaque_bytes(b"g"),
                TabStripText::new("G"),
            )
            .capabilities(TabStripGroupCapabilities::new().collapsible(true))
            .tab(
                TabStripTabDescriptor::new(
                    TabStripTabTarget::from_opaque_bytes(b"m"),
                    TabStripText::new("Member"),
                )
                .capabilities(TabStripTabCapabilities::new().selectable(true)),
            ),
        )
        .tab(
            TabStripTabDescriptor::new(
                TabStripTabTarget::from_opaque_bytes(b"tail"),
                TabStripText::new("Tail"),
            )
            .capabilities(TabStripTabCapabilities::new().selectable(true)),
        );
    assert_order(projection, &["P", "G", "Member", "Tail"]);
}

#[test]
fn public_group_tab_group_and_collapsed_empty_group_keep_order() {
    assert_order(
        TabStripProjection::new(
            1,
            TabStripCorrelation::from_opaque_bytes(b"group-tab-group"),
        )
        .group(
            TabStripGroupDescriptor::new(
                TabStripGroupTarget::from_opaque_bytes(b"group-a"),
                TabStripText::new("Group A"),
            )
            .capabilities(TabStripGroupCapabilities::new().collapsible(true)),
        )
        .tab(
            TabStripTabDescriptor::new(
                TabStripTabTarget::from_opaque_bytes(b"middle"),
                TabStripText::new("U"),
            )
            .capabilities(TabStripTabCapabilities::new().selectable(true)),
        )
        .group(
            TabStripGroupDescriptor::new(
                TabStripGroupTarget::from_opaque_bytes(b"group-b"),
                TabStripText::new("Group B"),
            )
            .capabilities(
                TabStripGroupCapabilities::new()
                    .collapsible(true)
                    .collapsed(true),
            ),
        ),
        &["Group A", "U", "Group B"],
    );
}

pub(super) fn assert_order(projection: TabStripProjection, labels: &[&str]) {
    let lease = EguiTextCommandSurfaceHostProjectionLease::new(token(), |_context| Ok(None))
        .with_tab_strip(TabStripProjectionLease::new(projection));
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease)
        .unwrap();
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut output = None;
    let mut full = context.run_ui(raw_input(), |ui| output = Some(root.show(ui).unwrap()));
    full.textures_delta.clear();
    let _ = output.expect("root output");
    let update = full
        .platform_output
        .accesskit_update
        .expect("accesskit update");
    let bounds = labels
        .iter()
        .map(|label| {
            update
                .nodes
                .iter()
                .find_map(|(_, node)| {
                    (matches!(node.role(), Role::Button | Role::Label)
                        && node.label() == Some(*label))
                    .then(|| node.bounds())
                    .flatten()
                })
                .expect(label)
        })
        .collect::<Vec<_>>();
    for rect in &bounds {
        assert!(
            [rect.x0, rect.y0, rect.x1, rect.y1]
                .iter()
                .all(|value| value.is_finite())
        );
        assert!(rect.x0 >= 0.0 && rect.x1 <= 1280.0 && rect.y0 >= 0.0 && rect.y1 <= 720.0);
        assert!(rect.x0 < rect.x1 && rect.y0 < rect.y1);
        assert_eq!(rect.y0, bounds[0].y0);
    }
    assert!(
        bounds.windows(2).all(|pair| pair[0].x1 <= pair[1].x0),
        "actual rectangles must preserve nonoverlapping host order: {bounds:?}"
    );
}

#[test]
fn passive_empty_groups_and_tabs_remain_accessible_in_root_order() {
    assert_order(
        TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"passive"))
            .group(TabStripGroupDescriptor::new(
                TabStripGroupTarget::from_opaque_bytes(b"passive-group"),
                TabStripText::new("Static Group"),
            ))
            .tab(TabStripTabDescriptor::new(
                TabStripTabTarget::from_opaque_bytes(b"passive-tab"),
                TabStripText::new("Static Tab"),
            )),
        &["Static Group", "Static Tab"],
    );
}
