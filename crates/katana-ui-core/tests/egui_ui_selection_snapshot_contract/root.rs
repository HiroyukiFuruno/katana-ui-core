use super::*;

#[test]
fn observations_distinguish_focus_composition_and_root_binding() {
    let context = egui::Context::default();
    let (mut root, _) = fixture("日本語⭐️\n☆", 3);
    assert_eq!(
        root.ui_selection_before_input().availability(),
        KucUiSelectionAvailability::Unfocused
    );
    for _ in 0..3 {
        frame(&context, &mut root, None);
    }
    let saved = root
        .ui_selection_before_input()
        .snapshot()
        .expect("focused")
        .clone();
    let (mut other, _) = fixture("日本語⭐️\n☆", 3);
    let different_root = other
        .restore_ui_selection_once(&saved.restore_request())
        .expect_err("different root must reject the snapshot");
    assert_eq!(different_root, KucUiSelectionRestoreError::DifferentRoot);
    assert_eq!(
        different_root.to_string(),
        "UI selection restore rejected: DifferentRoot"
    );
    assert!(format!("{different_root:?}").contains("DifferentRoot"));
    let mut result = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(640.0, 360.0),
            )),
            events: vec![egui::Event::Ime(egui::ImeEvent::Preedit {
                text: "にほん".into(),
                active_range_chars: None,
            })],
            ..Default::default()
        },
        |ui| {
            result = Some(root.show(ui).expect("show"));
        },
    );
    output.textures_delta.clear();
    let composed = result.expect("frame");
    assert_eq!(
        composed.ui_selection_after_input().availability(),
        KucUiSelectionAvailability::Composing
    );
    assert!(composed.ui_selection_after_input().snapshot().is_none());
    assert_eq!(
        root.restore_ui_selection_once(&saved.restore_request()),
        Err(KucUiSelectionRestoreError::Unavailable(
            KucUiSelectionAvailability::Composing
        ))
    );
}

#[test]
fn hidden_root_reports_unavailable_without_erasing_saved_ui_state() {
    let context = egui::Context::default();
    let (mut root, _) = fixture("日本語⭐️", 3);
    for _ in 0..3 {
        frame(&context, &mut root, None);
    }
    let saved = root
        .ui_selection_before_input()
        .snapshot()
        .expect("saved")
        .clone();
    let mut hidden = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(640.0, 360.0),
            )),
            ..Default::default()
        },
        |ui| {
            ui.set_invisible();
            hidden = Some(root.show(ui).expect("hidden show"));
        },
    );
    output.textures_delta.clear();
    let hidden = hidden.expect("frame");
    assert_eq!(
        hidden.ui_selection_after_input().availability(),
        KucUiSelectionAvailability::Hidden
    );
    assert!(hidden.ui_selection_after_input().snapshot().is_none());
    assert_eq!(
        root.restore_ui_selection_once(&saved.restore_request()),
        Err(KucUiSelectionRestoreError::Unavailable(
            KucUiSelectionAvailability::Hidden
        ))
    );
    frame(&context, &mut root, None);
    assert_eq!(
        root.ui_selection_before_input().availability(),
        KucUiSelectionAvailability::Unfocused
    );
    let surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("snapshot-contract").value("日本語⭐️"),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 640, 360),
    ));
    let mut text = TextSurfacePresentation::from_props(surface.props());
    text.selection_start = 3;
    text.selection_end = 3;
    text.focus_request = Some(TextSurfaceFocusRequest::new(
        TextSurfaceFocusRequestToken::new("focus-after-hidden"),
        true,
    ));
    root.synchronize(
        EguiTextCommandSurfaceHostProjectionEncoder::token(
            2,
            b"snapshot-root",
            EguiTextCommandSurfacePresentation {
                text_state_id: None,
                text,
                toolbar: None,
                floating: None,
                search: None,
                context_menu: None,
            },
            TextCommandSurfaceStyle::standard().expect("style"),
        )
        .expect("token"),
    )
    .expect("focus sync");
    for _ in 0..3 {
        frame(&context, &mut root, None);
    }
    assert_eq!(
        root.ui_selection_before_input().availability(),
        KucUiSelectionAvailability::FocusedEditable
    );
    assert_eq!(root.ui_selection_before_input().snapshot(), Some(&saved));
}
