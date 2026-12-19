#![cfg(feature = "egui")]

#[path = "text_command_surface/fixtures.rs"]
pub mod fixtures;

use katana_ui_core::atom::TextArea;

use katana_ui_core::egui::status_bar::EguiStatusBarAdapter;

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurface, EguiTextCommandSurfacePresentation, EguiTextCommandSurfaceRoot,
    EguiTextCommandSurfaceRootOutput, KucInteractionActionClass, KucInteractionLocatorError,
    KucInteractionRequestError, KucInteractionSelector, KucOpaqueClickContinuationError,
    KucSearchTraceContinuationError, KucTextSelectionContinuationError, TextCommandSurfaceStyle,
};

use katana_ui_core::molecule::command_chrome::{CommandChromeAction, CommandChromeToolbar};

use katana_ui_core::text_surface::{
    TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

#[test]
fn request_with_matching_root_and_revision_but_different_event_batch_is_stale() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let identity = "v032.correlation-stale";
    let mut event_root = EguiTextCommandSurfaceRoot::with_identity(
        identity,
        EguiTextCommandSurface::new(fixtures::text_surface_fixture())
            .with_toolbar(fixtures::toolbar_fixture()),
    )
    .expect("event root construction");

    let initial = render(&context, &mut event_root, Vec::new());
    let mut activation_input = egui::RawInput::default();
    initial
        .interaction_locator()
        .request(KucInteractionSelector::new(
            "inline-bold",
            KucInteractionActionClass::Toolbar,
        ))
        .expect("toolbar activation request")
        .apply_to_raw_input_once(&mut activation_input)
        .expect("toolbar activation input");
    let event_frame = render(&context, &mut event_root, activation_input.events);
    let request = event_frame
        .interaction_locator()
        .request(KucInteractionSelector::new(
            "inline-bold",
            KucInteractionActionClass::Toolbar,
        ))
        .expect("request bound to the event frame");

    let props = TextSurfaceProps::new(
        TextArea::new("v032.correlation-controlled")
            .stable_state_id("v032.correlation-controlled")
            .value("controlled"),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 640, 96),
    )
    .adapter_measured_viewport();
    let mut presentation = TextSurfacePresentation::from_props(&props);
    presentation.value = "controlled revision".to_owned();
    let mut controlled_root = EguiTextCommandSurfaceRoot::with_identity(
        identity,
        EguiTextCommandSurface::new(TextSurface::new(props)),
    )
    .expect("controlled root construction");
    assert!(
        controlled_root.synchronize_presentation(EguiTextCommandSurfacePresentation {
            text_state_id: None,
            text: presentation,
            toolbar: None,
            floating: None,
            search: None,
            context_menu: None,
        })
    );
    let current_frame = render(&context, &mut controlled_root, Vec::new());
    assert_eq!(
        event_frame.interaction_locator().state_revision(),
        current_frame.interaction_locator().state_revision()
    );

    let mut input = egui::RawInput {
        events: vec![egui::Event::Copy],
        ..egui::RawInput::default()
    };
    assert_eq!(
        current_frame
            .interaction_locator()
            .queue_request(request, &mut input),
        Err(KucInteractionRequestError::Stale)
    );
    assert_eq!(input.events, vec![egui::Event::Copy]);
}

#[path = "egui_v032_interaction_error_public_contract/text_selection_continuation_is.rs"]
mod text_selection_continuation_is;

#[path = "egui_v032_interaction_error_public_contract/text_debug_interaction.rs"]
mod text_debug_interaction;
use text_debug_interaction::{render, text_surface_fixture};

#[path = "egui_v032_interaction_error_public_contract/closed_fail_one.rs"]
mod closed_fail_one;
