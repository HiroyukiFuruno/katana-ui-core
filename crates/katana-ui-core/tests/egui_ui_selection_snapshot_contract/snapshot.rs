use super::*;

pub(super) fn synchronize(
    root: &mut EguiTextCommandSurfaceHostRoot,
    revision: u64,
    text: &str,
    readonly: bool,
    disabled: bool,
    selection: (usize, usize),
) {
    let surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("snapshot-contract").value(text),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 640, 360),
    ));
    let mut text = TextSurfacePresentation::from_props(surface.props());
    text.readonly = readonly;
    text.disabled = disabled;
    text.selection_start = selection.0;
    text.selection_end = selection.1;
    root.synchronize(
        EguiTextCommandSurfaceHostProjectionEncoder::token(
            revision,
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
    .expect("sync");
}

#[test]
fn snapshot_rejects_document_changes_and_unavailable_state_without_consuming_request() {
    let context = egui::Context::default();
    let (mut root, _) = fixture("abcdef", 2);
    for _ in 0..3 {
        frame(&context, &mut root, None);
    }
    let saved = root
        .ui_selection_before_input()
        .snapshot()
        .expect("saved")
        .clone();
    let request = saved.restore_request();
    synchronize(&mut root, 2, "abcdef", true, false, (2, 2));
    assert_eq!(
        root.ui_selection_before_input().availability(),
        KucUiSelectionAvailability::Readonly
    );
    assert_eq!(
        root.restore_ui_selection_once(&request),
        Err(KucUiSelectionRestoreError::Unavailable(
            KucUiSelectionAvailability::Readonly
        ))
    );
    synchronize(&mut root, 3, "abcdef", false, true, (2, 2));
    assert_eq!(
        root.ui_selection_before_input().availability(),
        KucUiSelectionAvailability::Disabled
    );
    assert_eq!(
        root.restore_ui_selection_once(&request),
        Err(KucUiSelectionRestoreError::Unavailable(
            KucUiSelectionAvailability::Disabled
        ))
    );
    synchronize(&mut root, 4, "changed", false, false, (2, 2));
    assert_eq!(
        root.restore_ui_selection_once(&request),
        Err(KucUiSelectionRestoreError::DifferentDocument)
    );
    synchronize(&mut root, 5, "abcdef", false, false, (2, 2));
    root.restore_ui_selection_once(&request)
        .expect("rejection must not consume request");
    assert_eq!(root.ui_selection_before_input().snapshot(), Some(&saved));
    synchronize(&mut root, 6, "abcdef", false, false, (5, 1));
    let reversed = root
        .ui_selection_before_input()
        .snapshot()
        .expect("reverse")
        .clone();
    synchronize(&mut root, 7, "abcdef", false, false, (1, 5));
    assert_ne!(root.ui_selection_before_input().snapshot(), Some(&reversed));
    root.restore_ui_selection_once(&reversed.restore_request())
        .expect("restore reverse");
    assert_eq!(root.ui_selection_before_input().snapshot(), Some(&reversed));
}

#[test]
fn discarded_pass_cannot_publish_a_reusable_snapshot() {
    let context = egui::Context::default();
    let (mut root, _) = fixture("日本語⭐️ abc", 3);
    for _ in 0..3 {
        frame(&context, &mut root, None);
    }
    let before = root.ui_selection_before_input();
    let mut passes = Vec::new();
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(640.0, 360.0),
            )),
            ..Default::default()
        },
        |ui| {
            let shown = root.show(ui).expect("show");
            assert!(
                shown.ui_selection_after_input().snapshot().is_none(),
                "pass is still provisional"
            );
            if ui.ctx().current_pass_index() == 0 {
                ui.ctx().request_discard("snapshot regression");
            }
            passes.push(shown);
        },
    );
    output.textures_delta.clear();
    assert_eq!(passes.len(), 2);
    assert_eq!(
        passes[0].ui_selection_after_input().availability(),
        KucUiSelectionAvailability::Provisional
    );
    assert!(passes[0].ui_selection_after_input().snapshot().is_none());
    assert_eq!(
        passes[1].ui_selection_after_input().availability(),
        KucUiSelectionAvailability::FocusedEditable
    );
    assert!(passes[1].ui_selection_after_input().snapshot().is_some());
    for pass in &passes {
        assert_eq!(
            pass.ui_selection_after_input().frame_number(),
            before.frame_number()
        );
    }
}
