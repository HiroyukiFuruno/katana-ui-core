use super::*;

pub(super) fn style() -> TextCommandSurfaceStyle {
    TextCommandSurfaceStyle {
        text_raster: fixtures::text_raster(),
        text_paint: fixtures::text_paint(),
        chrome_raster: fixtures::raster_style(),
        chrome_paint: fixtures::paint_style(),
        search: fixtures::search_style(),
    }
}

pub(super) fn render(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceRoot,
    events: Vec<egui::Event>,
) -> EguiTextCommandSurfaceRootOutput {
    let mut output = None;
    let mut full = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(fixtures::FRAME_WIDTH, fixtures::FRAME_HEIGHT),
            )),
            events,
            ..egui::RawInput::default()
        },
        |ui| output = Some(root.show(ui, &style())),
    );
    full.textures_delta.clear();
    output
        .expect("root did not run")
        .expect("root frame failed")
}

pub(super) fn text_surface_fixture() -> TextSurface {
    let value = "選択範囲 ⭐️";
    let mut props = TextSurfaceProps::new(
        TextArea::new("v032.text-selection")
            .stable_state_id("v032.text-selection")
            .value(value),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 640, 96),
    )
    .adapter_measured_viewport();
    props.accessibility_label = "v032 selection".to_owned();
    props.context_target_label = Some("v032 context target".to_owned());
    let mut presentation = TextSurfacePresentation::from_props(&props);
    presentation.selection_start = 0;
    presentation.selection_end = value.len();
    let mut surface = TextSurface::new(props);
    assert!(surface.synchronize_presentation(presentation));
    surface
}

#[test]
fn interaction_locator_debug_and_revision_are_public_and_stable() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = EguiTextCommandSurfaceRoot::with_identity(
        "v032.interaction-debug",
        EguiTextCommandSurface::new(fixtures::text_surface_fixture())
            .with_toolbar(fixtures::toolbar_fixture())
            .with_search_strip(fixtures::search_fixture(false)),
    )
    .expect("root construction");

    let initial = render(&context, &mut root, Vec::new());
    let locator = initial.interaction_locator();
    let request = locator
        .request(KucInteractionSelector::new(
            "inline-bold",
            KucInteractionActionClass::Toolbar,
        ))
        .expect("toolbar action");

    assert_eq!(format!("{locator:?}"), "KucInteractionLocator(..)");
    assert_eq!(format!("{request:?}"), "KucOpaqueInteractionRequest(..)");
    assert_eq!(locator.state_revision(), initial.frame().state_revision());
}

#[test]
fn actual_duplicate_toolbar_targets_fail_closed_before_raw_input() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let toolbar = CommandChromeToolbar::new()
        .action(CommandChromeAction::new("v032.duplicate", "first"))
        .action(CommandChromeAction::new("v032.duplicate", "second"));
    let mut root = EguiTextCommandSurfaceRoot::with_identity(
        "v032.duplicate-target",
        EguiTextCommandSurface::new(fixtures::text_surface_fixture()).with_toolbar(toolbar),
    )
    .expect("root construction");

    let output = render(&context, &mut root, Vec::new());
    let input = egui::RawInput::default();
    assert!(matches!(
        output
            .interaction_locator()
            .request(KucInteractionSelector::new(
                "v032.duplicate",
                KucInteractionActionClass::Toolbar,
            )),
        Err(KucInteractionLocatorError::Ambiguous)
    ));
    assert!(input.events.is_empty());
}

#[test]
fn interaction_error_debug_masking() {
    assert_eq!(
        format!("{}", KucInteractionRequestError::AlreadyQueued),
        "interaction request is already queued"
    );
    assert_eq!(
        format!("{}", KucInteractionLocatorError::Duplicate),
        "interaction action is duplicated"
    );
    assert_eq!(
        format!("{}", KucOpaqueClickContinuationError::AlreadyApplied),
        "click continuation step was already applied"
    );
    assert_eq!(
        format!("{}", KucSearchTraceContinuationError::Unavailable),
        "search trace is unavailable"
    );
    assert_eq!(
        format!("{}", KucSearchTraceContinuationError::FocusNotEstablished),
        "search query focus was not established"
    );
    assert_eq!(
        format!("{}", KucTextSelectionContinuationError::FloatingNotVisible),
        "text-selection continuation did not open floating output"
    );
}

#[test]
fn search_trace_fails_closed_without_text_input_target() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = EguiTextCommandSurfaceRoot::with_identity(
        "v032.search-missing",
        EguiTextCommandSurface::new(fixtures::text_surface_fixture()),
    )
    .expect("root construction");

    let output = render(&context, &mut root, Vec::new());
    let locator = output.interaction_locator();
    assert_eq!(
        locator.begin_search_trace().expect_err("missing query"),
        KucSearchTraceContinuationError::Unavailable
    );
    assert_eq!(
        format!("{}", KucSearchTraceContinuationError::Unavailable),
        "search trace is unavailable"
    );
}
