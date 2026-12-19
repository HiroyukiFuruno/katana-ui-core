use super::*;

#[test]
fn global_menu_and_preview_render_together_across_real_root_frames() {
    let context = egui::Context::default();
    let mut root = base_root();
    root.attach_editor_viewport(preview_lease());
    root.global_actions = Some(KucGlobalActionsProjection::new("Actions").action(
        KucGlobalAction::new(
            KucGlobalActionTarget::from_opaque_bytes(b"preview-global-action"),
            "Preview action",
            KucGlobalShortcut::new(egui::Key::F, egui::Modifiers::COMMAND),
        ),
    ));

    let (_, initial) = root_frame(&context, &mut root, Vec::new());
    let (_, activated) = root_frame(
        &context,
        &mut root,
        vec![egui::Event::Key {
            key: egui::Key::F,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND,
        }],
    );

    assert!(root.global_renderer.is_some());
    assert!(
        initial
            .artifact_order()
            .contains(&EguiTextCommandSurfaceChild::Preview)
    );
    assert!(
        activated
            .artifact_order()
            .contains(&EguiTextCommandSurfaceChild::Preview)
    );
    assert!(activated.events().has_global_events());
}

#[test]
fn duplicate_command_family_is_rejected_before_render() {
    let surface = EguiTextCommandSurface::new(EguiTextSurfaceForTest::surface())
        .with_toolbar(CommandChromeToolbar::new().action(CommandChromeAction::new("p", "P")))
        .with_floating_toolbar(
            CommandChromeToolbar::new().action(CommandChromeAction::new("f", "F")),
            FloatingCommandToolbarVisibility::Visible,
        );
    let mut root = EguiTextCommandSurfaceRoot::with_identity("duplicate-family", surface)
        .expect("duplicate family is rejected at render time");
    let style = TextCommandSurfaceStyle::standard().expect("standard root style");
    let context = egui::Context::default();
    let mut result = None;
    crate::egui::run_ui_discard(
        &context,
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(640.0, 360.0),
            )),
            ..egui::RawInput::default()
        },
        |ui| result = Some(root.show(ui, &style)),
    );
    let error = result
        .expect("root invocation")
        .expect_err("duplicate family must fail");
    assert!(matches!(
        error,
        EguiTextCommandSurfaceRootError::Surface(
            EguiTextCommandSurfaceError::DuplicateCommandFamilyMount { .. }
        )
    ));
}

#[test]
fn distinct_command_families_render_once_in_their_slots() {
    let surface = EguiTextCommandSurface::new(selected_surface())
        .with_toolbar(
            CommandChromeToolbar::new()
                .command_family(CommandChromeFamilyId::new("primary"))
                .action(CommandChromeAction::new("p", "P")),
        )
        .with_floating_toolbar(
            CommandChromeToolbar::new()
                .command_family(CommandChromeFamilyId::new("floating"))
                .action(CommandChromeAction::new("f", "F")),
            FloatingCommandToolbarVisibility::Visible,
        );
    let mut root = EguiTextCommandSurfaceRoot::with_identity("distinct-families", surface)
        .expect("distinct family root");
    let output = render(&context_for_test(), &mut root);
    assert_eq!(
        output.toolbar_record.as_ref().map(|record| {
            record
                .actions
                .iter()
                .filter(|action| action.action_id == "p")
                .count()
        }),
        Some(1)
    );
    assert_eq!(
        output
            .floating
            .as_ref()
            .and_then(|value| value.record.as_ref())
            .map(|record| {
                record
                    .toolbar
                    .actions
                    .iter()
                    .filter(|action| action.action_id == "f")
                    .count()
            }),
        Some(1)
    );
}

#[test]
fn floating_only_surface_remains_supported() {
    let surface = EguiTextCommandSurface::new(selected_surface()).with_floating_toolbar(
        CommandChromeToolbar::new().action(CommandChromeAction::new("f", "F")),
        FloatingCommandToolbarVisibility::Visible,
    );
    let mut root = EguiTextCommandSurfaceRoot::with_identity("floating-only", surface)
        .expect("floating-only root");
    let output = render(&context_for_test(), &mut root);
    assert!(output.toolbar_record.is_none());
    assert!(output.floating.and_then(|value| value.record).is_some());
}

pub(super) fn render(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceRoot,
) -> EguiTextCommandSurfaceRootOutput {
    let mut output = None;
    let style = TextCommandSurfaceStyle::standard().expect("standard root style");
    crate::egui::run_ui_discard(
        context,
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(640.0, 360.0),
            )),
            ..egui::RawInput::default()
        },
        |ui| output = Some(root.show(ui, &style)),
    );
    output.expect("root frame").expect("root render")
}
