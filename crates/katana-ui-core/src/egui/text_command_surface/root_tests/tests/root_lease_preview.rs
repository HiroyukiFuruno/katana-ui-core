use super::*;

pub(super) fn base_root() -> EguiTextCommandSurfaceRoot {
    let surface = EguiTextCommandSurface::new(EguiTextSurfaceForTest::surface())
        .with_toolbar(CommandChromeToolbar::new().action(CommandChromeAction::new("base", "基準")));
    EguiTextCommandSurfaceRoot::with_identity("base-root", surface).expect("base fixture root")
}

pub(super) fn preview_lease() -> EditorViewportProjectionLease {
    EditorViewportProjectionLease::new(
        UiImageSurfaceProps::new("root-composite-preview", 100, 900, vec![255; 100 * 900 * 4])
            .expect("preview"),
    )
    .with_scrollable_preview(50)
}

pub(super) fn root_frame(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceRoot,
    events: Vec<egui::Event>,
) -> (egui::FullOutput, EguiTextCommandSurfaceRootOutput) {
    let style = TextCommandSurfaceStyle::standard().expect("style");
    let mut result = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(640.0, 360.0),
            )),
            events,
            ..Default::default()
        },
        |ui| result = Some(root.show(ui, &style)),
    );
    output.textures_delta.clear();
    (output, result.expect("root frame").expect("root output"))
}

pub(super) fn back_to_top_bounds(output: &egui::FullOutput) -> egui::Rect {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(_, node)| {
                (node.role() == egui::accesskit::Role::Button && node.label() == Some("先頭へ戻る"))
                    .then(|| node.bounds())
                    .flatten()
            })
        })
        .map(|bounds| {
            egui::Rect::from_min_max(
                egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
            )
        })
        .expect("back-to-top AccessKit bounds")
}

#[test]
fn root_composite_orders_and_renders_the_scrolled_back_to_top_preview() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = base_root();
    root.attach_editor_viewport(preview_lease());
    let (_, initial) = root_frame(&context, &mut root, Vec::new());
    let (platform, scrolled) = root_frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(egui::pos2(480.0, 180.0)),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                phase: egui::TouchPhase::Move,
                delta: egui::vec2(0.0, -100.0),
                source: egui::MouseWheelSource::Unknown,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    let button_bounds = back_to_top_bounds(&platform);
    assert!(button_bounds.min.x >= 0.0 && button_bounds.max.x <= 640.0);
    assert!(button_bounds.min.y >= 0.0 && button_bounds.max.y <= 360.0);
    let text = scrolled
        .artifact_order()
        .iter()
        .position(|child| *child == EguiTextCommandSurfaceChild::Text)
        .expect("text artifact");
    let preview = scrolled
        .artifact_order()
        .iter()
        .position(|child| *child == EguiTextCommandSurfaceChild::Preview)
        .expect("preview artifact");
    assert!(text < preview);
    assert_ne!(initial.rgba_pixels(), scrolled.rgba_pixels());
}

#[test]
fn status_diagnostics_lease_mounts_both_children_in_an_actual_root_frame() {
    let mut root = EguiTextCommandSurfaceRoot::with_identity(
        "status-diagnostics-root",
        EguiTextCommandSurface::new(EguiTextSurfaceForTest::surface()),
    )
    .expect("status diagnostics root");
    root.attach_status_diagnostics(
        StatusDiagnosticsProjectionLease::new()
            .with_status_bar(crate::molecule::StatusBar::new("status").segment(
                crate::molecule::StatusBarSegment::new("status-segment", "Ready"),
            ))
            .with_diagnostics_list(crate::molecule::DiagnosticsList::new("diagnostics")),
    );

    let output = render(&context_for_test(), &mut root);

    assert!(
        output
            .artifact_order()
            .contains(&crate::egui::text_command_surface::EguiTextCommandSurfaceChild::StatusBar)
    );
    assert!(output.artifact_order().contains(
        &crate::egui::text_command_surface::EguiTextCommandSurfaceChild::DiagnosticsList,
    ));
}

pub(super) fn context_for_test() -> egui::Context {
    egui::Context::default()
}

#[test]
fn narrow_actual_root_fails_closed_before_issuing_a_selection_continuation() {
    let context = egui::Context::default();
    let mut root = base_root();
    let style = TextCommandSurfaceStyle::standard().expect("standard root style");
    let mut output = None;
    crate::egui::run_ui_discard(
        &context,
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(20.0, 80.0),
            )),
            ..egui::RawInput::default()
        },
        |ui| output = Some(root.show(ui, &style)),
    );
    let output = output
        .expect("narrow root frame ran")
        .expect("narrow root frame renders");

    assert!(matches!(
        output.interaction_locator().begin_text_selection(),
        Err(KucTextSelectionContinuationError::Unavailable)
    ));
}
