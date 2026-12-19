use super::*;

#[test]
fn extended_pointer_press_keeps_the_existing_selection_anchor() {
    let mut surface = surface();
    let layout = layout();
    let star_start = "日本".len();
    let _ = surface.apply_action(TextSurfaceAction::TextArea(TextAreaAction::Select(
        crate::atom::TextAreaSelection {
            start: star_start,
            end: star_start,
        },
    )));

    let extended = surface.apply_layout_action(
        &layout,
        TextSurfaceLayoutAction::PointerPress {
            point: TextSurfacePoint::new(46, 8),
            extend_selection: true,
        },
    );

    assert!(extended.handled);
    assert_eq!(star_start, extended.state.text_area.selection.start);
    assert_eq!("日本⭐️A".len(), extended.state.text_area.selection.end);
}

#[test]
fn scroll_context_and_composition_cancel_stay_in_the_text_surface_contract() {
    let mut surface = surface();
    let layout = layout();
    let scroll = surface.apply_action(TextSurfaceAction::ScrollBy {
        delta_x: 3,
        delta_y: 17,
    });
    let context = surface.apply_action(TextSurfaceAction::RequestContextTarget {
        selection: UiTextSelectionRange::new(2, 3),
    });
    let _ = surface.apply_action(TextSurfaceAction::TextArea(TextAreaAction::composition(
        TextAreaCompositionPhase::Update,
        "かな",
        "かな".len(),
    )));
    let cancel = surface.apply_action(TextSurfaceAction::CancelComposition);
    let frame = surface.frame(&layout);

    assert!(matches!(
        scroll.events.as_slice(),
        [TextSurfaceEvent::Scrolled {
            scroll_x: 3,
            scroll_y: 17,
        }]
    ));
    assert!(matches!(
        context.events.as_slice(),
        [TextSurfaceEvent::ContextTargetRequested { selection }]
            if *selection == UiTextSelectionRange::new(2, 3)
    ));
    assert!(cancel.handled);
    assert!(matches!(
        cancel.events.as_slice(),
        [TextSurfaceEvent::CompositionCancelled]
    ));
    assert!(cancel.state.text_area.composition.is_none());
    assert_eq!(3, frame.viewport.scroll_x);
    assert_eq!(17, frame.viewport.scroll_y);
}

#[test]
fn synchronized_scroll_bounds_clamp_wheel_offsets_and_preserve_typed_events() {
    let mut surface = surface();
    surface.synchronize_scroll_bounds(UiRect::new(0, 0, 128, 72), UiRect::new(32, 0, 96, 40));

    let lower = surface.apply_action(TextSurfaceAction::ScrollBy {
        delta_x: 400,
        delta_y: 400,
    });
    let upper = surface.apply_action(TextSurfaceAction::ScrollBy {
        delta_x: -400,
        delta_y: -400,
    });

    assert!(matches!(
        lower.events.as_slice(),
        [TextSurfaceEvent::Scrolled {
            scroll_x: 32,
            scroll_y: 32,
        }]
    ));
    assert!(matches!(
        upper.events.as_slice(),
        [TextSurfaceEvent::Scrolled {
            scroll_x: 0,
            scroll_y: 0,
        }]
    ));
    assert_eq!(0, upper.state.scroll_x);
    assert_eq!(0, upper.state.scroll_y);
}

#[test]
fn key_chords_preserve_the_embedded_text_area_submit_and_newline_contract() {
    let mut surface = surface();

    let submit = surface.apply_action(TextSurfaceAction::Key(TextAreaKeyChord::enter()));
    let newline = surface.apply_action(TextSurfaceAction::Key(TextAreaKeyChord::shift_enter()));

    assert!(submit.handled);
    assert!(
        submit
            .events
            .contains(&TextSurfaceEvent::TextArea(TextAreaEvent::Submit(
                "日本⭐️A".to_string()
            )))
    );
    assert!(newline.handled);
    assert!(
        newline
            .events
            .contains(&TextSurfaceEvent::TextArea(TextAreaEvent::InsertNewline))
    );
    assert_eq!("日本⭐️A\n", surface.state().text_area.value);
}

#[test]
fn invalid_text_area_options_emit_typed_key_validation_failure() {
    let mut surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("invalid-editor").min_rows(0),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT),
    ));
    let key = TextAreaKeyChord::enter();
    let outcome = surface.apply_action(TextSurfaceAction::Key(key));
    assert!(!outcome.handled);
    assert!(matches!(
        outcome.events.as_slice(),
        [TextSurfaceEvent::KeyValidationFailed { key: actual, .. }] if *actual == key
    ));
}
