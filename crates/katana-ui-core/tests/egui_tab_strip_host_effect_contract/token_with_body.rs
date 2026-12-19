use super::*;

pub(super) fn token_with_body(
    revision: u64,
    body: &str,
) -> katana_ui_core::egui::text_command_surface::EguiTextCommandSurfacePresentationToken {
    let surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("cancel-body").value(body),
        Vec::<UiTextSpan>::new(),
        TextSurfaceViewport::new(0, 0, 1280, 720),
    ));
    EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"cancel-body",
        EguiTextCommandSurfacePresentation {
            text_state_id: Some(UiStateId::new("cancel-body-text")),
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

pub(super) fn frame_with_record(
    context: &egui::Context,
    root: &mut katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
) -> (
    katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    egui::FullOutput,
) {
    let mut shown = None;
    let mut output = context.run_ui(tab_host_effects::input(events), |ui| {
        shown = Some(root.show(ui).expect("host root frame"));
    });
    output.textures_delta.clear();
    (shown.expect("host root frame"), output)
}

pub(super) fn text_input_value(output: &egui::FullOutput) -> Option<String> {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update
                .nodes
                .iter()
                .find(|(_, node)| node.role() == egui::accesskit::Role::MultilineTextInput)
                .and_then(|(_, node)| node.value().map(str::to_owned))
        })
}

pub(super) fn draggable_projection_with_correlation(
    revision: u64,
    correlation: TabStripCorrelation,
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
    let tab = |target, label| {
        TabStripTabDescriptor::new(target, TabStripText::new(label)).capabilities(
            TabStripTabCapabilities::new()
                .selectable(true)
                .draggable(true)
                .accepts_tab_drop(true),
        )
    };
    TabStripProjection::new(revision, correlation)
        .tab(tab(first, first_label))
        .tab(tab(second, second_label))
}
