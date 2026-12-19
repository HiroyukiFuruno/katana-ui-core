use super::*;

pub(super) fn frame_with_max_texture_side(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
    host: &mut Host,
    max_texture_side: usize,
) -> egui::FullOutput {
    context.enable_accesskit();
    let mut result = None;
    let output = context.run_ui(
        egui::RawInput {
            max_texture_side: Some(max_texture_side),
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 640.0),
            )),
            events,
            ..Default::default()
        },
        |ui| result = Some(root.show(ui).expect("show")),
    );
    result
        .expect("frame")
        .forward_events_once(host)
        .expect("forward");
    output
}

pub(super) fn key(key: egui::Key) -> Vec<egui::Event> {
    [true, false]
        .map(|pressed| egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        })
        .to_vec()
}

pub(super) fn mode(value: u8) -> SearchResultMode {
    SearchResultMode {
        target: target(value),
        label: format!("mode{value}"),
        query: String::new(),
        include: Some(String::new()),
        exclude: Some(String::new()),
        options: Vec::new(),
        history: Vec::new(),
        results: Vec::new(),
        searched: false,
    }
}

#[test]
fn search_dialog_wrapped_labels_and_snippets_respect_texture_limit() {
    let context = egui::Context::default();
    let mut root = root();
    let mut host = Host::default();
    let mut active = mode(1);
    active.searched = true;
    active.results = vec![SearchResultRow {
        target: target(8),
        label: "wrapped label ".repeat(400),
        auxiliary_label: Some("auxiliary label".into()),
        snippet: Some(
            (1..=96)
                .map(|line| format!("snippet line {line:02}"))
                .collect::<Vec<_>>()
                .join("\n"),
        ),
        highlights: vec![(0, 7)],
        disabled: false,
    }];
    root.synchronize_selection_dialog(
        SelectionDialogProjectionLease::new(
            1,
            "検索",
            controls(),
            SelectionDialogProjection::Search(SearchResultProjection {
                modes: vec![active, mode(2)],
                active_mode: target(1),
            }),
        )
        .expect("lease"),
    )
    .expect("attach");
    let mut sizes = Vec::new();
    for _ in 0..4 {
        let mut output =
            frame_with_max_texture_side(&context, &mut root, Vec::new(), &mut host, 1024);
        sizes.extend(
            output
                .textures_delta
                .set
                .values()
                .flat_map(|deltas| deltas.iter().map(|delta| delta.image.resolution())),
        );
        output.textures_delta.clear();
    }
    assert!(
        !sizes.is_empty(),
        "dialog must upload wrapped text textures"
    );
    assert!(
        sizes
            .iter()
            .all(|[width, height]| *width <= 1024 && *height <= 1024),
        "dialog texture sizes exceeded backend limit: {sizes:?}"
    );
}

#[test]
fn search_dialog_mode_switch_round_trip_retains_each_query() {
    let context = egui::Context::default();
    let mut root = root();
    let mut host = Host::default();
    let projection = SelectionDialogProjection::Search(SearchResultProjection {
        modes: vec![mode(1), mode(2)],
        active_mode: target(1),
    });
    root.synchronize_selection_dialog(
        SelectionDialogProjectionLease::new(1, "modes", controls(), projection).expect("lease"),
    )
    .expect("attach");
    for _ in 0..3 {
        frame(&context, &mut root, Vec::new(), &mut host);
    }
    frame(
        &context,
        &mut root,
        vec![egui::Event::Text("日本語".into())],
        &mut host,
    );
    let (_, output) = frame(&context, &mut root, Vec::new(), &mut host);
    let (_, output) = frame(&context, &mut root, ax_click(&output, "mode2"), &mut host);
    frame(&context, &mut root, ax_click(&output, "mode1"), &mut host);
    assert!(
        host.operations
            .contains(&SelectionDialogOperation::ModeChanged { mode: target(2) })
    );
    assert!(
        host.operations
            .contains(&SelectionDialogOperation::ModeChanged { mode: target(1) })
    );
    assert!(
        host.operations
            .contains(&SelectionDialogOperation::QueryChanged {
                mode: target(1),
                value: "日本語".into()
            })
    );
}
