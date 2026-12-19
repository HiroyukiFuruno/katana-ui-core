use super::*;

pub fn projection_with_group_actions(
    revision: u64,
    group: TabStripGroupTarget,
    member: TabStripTabTarget,
) -> TabStripProjection {
    let popup = TabStripGroupPopupPresentation::new()
        .entry(TabStripMenuEntry::action(
            TabStripText::new("Ungroup"),
            TabStripText::new("Ungroup"),
            TabStripMenuOperation::Ungroup,
        ))
        .entry(TabStripMenuEntry::action(
            TabStripText::new("Close group"),
            TabStripText::new("Close group"),
            TabStripMenuOperation::CloseGroup,
        ));
    TabStripProjection::new(
        revision,
        TabStripCorrelation::from_opaque_bytes(b"group-actions"),
    )
    .group(
        TabStripGroupDescriptor::new(group, TabStripText::new("操作グループ"))
            .capabilities(
                TabStripGroupCapabilities::new()
                    .collapsible(true)
                    .menu_available(true)
                    .ungroupable(true)
                    .closeable(true),
            )
            .tab(
                TabStripTabDescriptor::new(member, TabStripText::new("メンバー"))
                    .capabilities(TabStripTabCapabilities::new().selectable(true)),
            )
            .popup(popup),
    )
}

pub fn projection_with_draggable_tabs(
    revision: u64,
    first: TabStripTabTarget,
    second: TabStripTabTarget,
) -> TabStripProjection {
    let first_is_drag = first == TabStripTabTarget::from_opaque_bytes(b"drag-first");
    let first_label = if first_is_drag {
        "ドラッグタブ"
    } else {
        "移動先"
    };
    let second_label = if first_is_drag {
        "移動先"
    } else {
        "ドラッグタブ"
    };
    TabStripProjection::new(
        revision,
        TabStripCorrelation::from_opaque_bytes(b"tab-drag"),
    )
    .tab(
        TabStripTabDescriptor::new(first, TabStripText::new(first_label)).capabilities(
            TabStripTabCapabilities::new()
                .selectable(true)
                .draggable(true)
                .accepts_tab_drop(true),
        ),
    )
    .tab(
        TabStripTabDescriptor::new(second, TabStripText::new(second_label)).capabilities(
            TabStripTabCapabilities::new()
                .selectable(true)
                .draggable(true)
                .accepts_tab_drop(true),
        ),
    )
}

pub fn input(events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1280.0, 720.0),
        )),
        events,
        ..Default::default()
    }
}

pub fn frame(
    context: &egui::Context,
    root: &mut katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    let mut output = context.run_ui(input(events), |ui| {
        root.show(ui).unwrap();
    });
    output.textures_delta.clear();
    output
}

pub fn button_bounds(output: &egui::FullOutput, label: &str) -> egui::Rect {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(_, node)| {
                (node.label() == Some(label))
                    .then(|| node.bounds())
                    .flatten()
                    .map(|bounds| {
                        egui::Rect::from_min_max(
                            egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                            egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
                        )
                    })
            })
        })
        .unwrap_or_else(|| {
            let labels = output
                .platform_output
                .accesskit_update
                .as_ref()
                .map(|update| {
                    update
                        .nodes
                        .iter()
                        .filter_map(|(_, node)| node.label().map(str::to_owned))
                        .collect::<Vec<_>>()
                });
            panic!("missing AX button {label}; labels={labels:?}")
        })
}

pub fn button_bounds_all(output: &egui::FullOutput, label: &str) -> Vec<egui::Rect> {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .into_iter()
        .flat_map(|update| update.nodes.iter())
        .filter_map(|(_, node)| {
            (node.label() == Some(label))
                .then(|| node.bounds())
                .flatten()
                .map(|bounds| {
                    egui::Rect::from_min_max(
                        egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                        egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
                    )
                })
        })
        .collect()
}
