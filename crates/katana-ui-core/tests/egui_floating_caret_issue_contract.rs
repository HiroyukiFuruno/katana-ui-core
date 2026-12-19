#![cfg(feature = "egui")]

#[path = "floating_caret_fixtures.rs"]
mod fixtures;

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurface, EguiTextCommandSurfaceRoot, KucInteractionActionClass,
    KucInteractionSelector, TextCommandSurfaceStyle,
};

use katana_ui_core::molecule::command_chrome::FloatingCommandToolbarVisibility;

#[test]
fn legacy_visible_does_not_expose_focused_collapsed_caret_toolbar() {
    let context = egui::Context::default();
    let mut text = fixtures::text_surface_fixture();
    let mut presentation =
        katana_ui_core::text_surface::TextSurfacePresentation::from_props(text.props());
    presentation.focus_request = Some(katana_ui_core::text_surface::TextSurfaceFocusRequest::new(
        katana_ui_core::text_surface::TextSurfaceFocusRequestToken::new("legacy-focus"),
        true,
    ));
    let _ = text.synchronize_presentation(presentation);
    let surface = EguiTextCommandSurface::new(text).with_floating_toolbar(
        fixtures::floating_toolbar_fixture(),
        FloatingCommandToolbarVisibility::Visible,
    );
    let mut root =
        EguiTextCommandSurfaceRoot::with_identity("floating-caret-legacy", surface).expect("root");
    let frame = render(&context, &mut root, Vec::new());
    assert!(matches!(
        frame
            .interaction_locator()
            .request(KucInteractionSelector::new(
                "floating-bold",
                KucInteractionActionClass::FloatingToolbar,
            )),
        Err(katana_ui_core::egui::text_command_surface::KucInteractionLocatorError::Missing)
            | Err(katana_ui_core::egui::text_command_surface::KucInteractionLocatorError::Hidden)
    ));
}

fn focused_caret_root(
    identity: &str,
    readonly: bool,
    disabled: bool,
) -> EguiTextCommandSurfaceRoot {
    let mut text = fixtures::text_surface_fixture();
    let mut presentation =
        katana_ui_core::text_surface::TextSurfacePresentation::from_props(text.props());
    presentation.readonly = readonly;
    presentation.disabled = disabled;
    presentation.focus_request = Some(katana_ui_core::text_surface::TextSurfaceFocusRequest::new(
        katana_ui_core::text_surface::TextSurfaceFocusRequestToken::new(identity),
        true,
    ));
    let _ = text.synchronize_presentation(presentation);
    let surface = EguiTextCommandSurface::new(text).with_floating_toolbar(
        fixtures::floating_toolbar_fixture(),
        FloatingCommandToolbarVisibility::VisibleAtCaret,
    );
    EguiTextCommandSurfaceRoot::with_identity(identity, surface).expect("root")
}

fn assert_floating_hidden(
    frame: &katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceRootOutput,
) {
    assert!(matches!(
        frame
            .interaction_locator()
            .request(KucInteractionSelector::new(
                "floating-bold",
                KucInteractionActionClass::FloatingToolbar,
            )),
        Err(katana_ui_core::egui::text_command_surface::KucInteractionLocatorError::Missing)
            | Err(katana_ui_core::egui::text_command_surface::KucInteractionLocatorError::Hidden)
    ));
}

#[test]
fn readonly_and_disabled_focused_collapsed_carets_hide_floating_toolbar() {
    let context = egui::Context::default();
    for (identity, readonly, disabled) in [
        ("floating-readonly", true, false),
        ("floating-disabled", false, true),
    ] {
        let mut root = focused_caret_root(identity, readonly, disabled);
        let frame = render(&context, &mut root, Vec::new());
        assert_floating_hidden(&frame);
    }
}

#[test]
fn focus_loss_and_escape_dismiss_focused_collapsed_caret_toolbar() {
    let context = egui::Context::default();
    let mut root = focused_caret_root("floating-focus-loss", false, false);
    let _ = render(&context, &mut root, Vec::new());
    let mut presentation = katana_ui_core::text_surface::TextSurfacePresentation::from_props(
        fixtures::text_surface_fixture().props(),
    );
    presentation.focus_request = Some(katana_ui_core::text_surface::TextSurfaceFocusRequest::new(
        katana_ui_core::text_surface::TextSurfaceFocusRequestToken::new("focus-loss"),
        false,
    ));
    let _ = root.synchronize_presentation(
        katana_ui_core::egui::text_command_surface::EguiTextCommandSurfacePresentation {
            text_state_id: None,
            text: presentation,
            toolbar: None,
            floating: None,
            search: None,
            context_menu: None,
        },
    );
    let frame = render(&context, &mut root, Vec::new());
    assert_floating_hidden(&frame);

    let mut escaped_root = focused_caret_root("floating-escape", false, false);
    let _ = render(&context, &mut escaped_root, Vec::new());
    let frame = render(
        &context,
        &mut escaped_root,
        vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    assert_floating_hidden(&frame);
}

#[path = "egui_floating_caret_issue_contract/visible_at_caret.rs"]
mod visible_at_caret;
use visible_at_caret::render;
