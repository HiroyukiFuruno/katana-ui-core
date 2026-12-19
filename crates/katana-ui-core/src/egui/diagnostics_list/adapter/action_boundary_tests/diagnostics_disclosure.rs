use super::*;

pub(super) fn run_show_frame(
    context: &egui::Context,
    adapter: &mut EguiDiagnosticsListAdapter,
    diagnostics: &mut DiagnosticsList,
    events: Vec<egui::Event>,
) -> EguiDiagnosticsListOutput {
    let mut result = None;
    crate::egui::run_ui_discard(
        context,
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                TEST_SCREEN_SIZE,
            )),
            events,
            ..egui::RawInput::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                result = Some(adapter.show(ui, diagnostics));
            });
        },
    );
    result
        .expect("diagnostics frame should run")
        .expect("diagnostics adapter should render")
}

pub(super) fn diagnostics_with_first_item(item: DiagnosticItem) -> DiagnosticsList {
    (0..EXTRA_ITEM_COUNT).fold(
        DiagnosticsList::new("診断").item(item),
        |diagnostics, index| {
            diagnostics.item(DiagnosticItem::new(
                format!("plain-{index}"),
                DiagnosticSeverity::Warning,
                format!("通常項目 {index}"),
                DiagnosticLocation::new("src/lib.rs", index + 2, 1),
            ))
        },
    )
}

pub(super) fn quickfix_diagnostics() -> DiagnosticsList {
    diagnostics_with_first_item(
        DiagnosticItem::new(
            "quick",
            DiagnosticSeverity::Error,
            "クイック修正対象",
            DiagnosticLocation::new("src/lib.rs", 1, 1),
        )
        .quickfix(DiagnosticAction::new("quickfix", "Quick fix")),
    )
}

pub(super) fn disclosure_diagnostics() -> DiagnosticsList {
    diagnostics_with_first_item(
        DiagnosticItem::new(
            "preview",
            DiagnosticSeverity::Error,
            "修正プレビュー対象",
            DiagnosticLocation::new("src/lib.rs", 1, 1),
        )
        .fix_preview(DiagnosticFixPreview::new(CodeDiff::new("preview"))),
    )
}

pub(super) fn key_event(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

pub(super) fn click_events(pointer: egui::Pos2) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(pointer),
        egui::Event::PointerButton {
            pos: pointer,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        },
        egui::Event::PointerButton {
            pos: pointer,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

#[test]
fn partially_clipped_disclosure_only_accepts_clicks_inside_visible_row() {
    let context = egui::Context::default();
    let mut adapter = EguiDiagnosticsListAdapter::new("diagnostics-partial-disclosure")
        .expect("diagnostics adapter should initialize");
    let mut diagnostics = disclosure_diagnostics();
    let style = DiagnosticsListStyle::standard();
    let clipped_amount = style.row_height / 2.0;
    adapter.scroll_y = clipped_amount;

    let initial = run_show_frame(&context, &mut adapter, &mut diagnostics, Vec::new());
    let surface = DiagnosticsPaint::egui_rect(initial.paint_plan.surface_bounds);
    let viewport_top = surface.top() + style.header_height + style.scope_row_height;
    let disclosure_center_x = surface.left()
        + super::super::super::paint::DIAGNOSTICS_SMALL_INSET
        + super::super::super::paint::DIAGNOSTICS_DISCLOSURE_WIDTH / 2.0;
    let visible_first_row_height = style.row_height - clipped_amount;
    let inside = egui::pos2(
        disclosure_center_x,
        viewport_top + visible_first_row_height / 2.0,
    );
    let outside = egui::pos2(
        disclosure_center_x,
        viewport_top + visible_first_row_height + style.row_height / 4.0,
    );

    let outside_output = run_show_frame(
        &context,
        &mut adapter,
        &mut diagnostics,
        click_events(outside),
    );
    assert!(outside_output.events.iter().any(|event| {
        matches!(event, DiagnosticsListEvent::DiagnosticSelected { id } if id.as_str() == "plain-0")
    }));
    assert!(!outside_output.events.iter().any(|event| {
        matches!(event, DiagnosticsListEvent::DiagnosticFixPreviewToggled { id, .. } if id.as_str() == "preview")
    }));

    let inside_output = run_show_frame(
        &context,
        &mut adapter,
        &mut diagnostics,
        click_events(inside),
    );
    assert!(inside_output.events.iter().any(|event| {
        matches!(event, DiagnosticsListEvent::DiagnosticFixPreviewToggled { id, expanded: true } if id.as_str() == "preview")
    }));
}
