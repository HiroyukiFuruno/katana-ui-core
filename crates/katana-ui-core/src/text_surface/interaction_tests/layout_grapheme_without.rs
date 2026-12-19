use super::*;

#[test]
fn layout_converts_collapsed_and_selected_grapheme_ranges_without_scalar_boundaries() {
    let layout = layout();
    let star_start = "日本".len();
    let star_end = "日本⭐️".len();

    assert_eq!(
        UiTextSelectionRange::caret(2),
        layout.grapheme_range_for_byte_offsets(star_start, star_start)
    );
    assert_eq!(
        (star_start, star_end),
        layout.byte_offsets_for_grapheme_range(UiTextSelectionRange::new(2, 3))
    );
    assert_eq!(
        (star_end, star_start),
        layout.byte_offsets_for_grapheme_range(UiTextSelectionRange::new(3, 2))
    );
}

#[test]
fn pointer_drag_uses_layout_geometry_to_select_the_full_star_grapheme() {
    let mut surface = surface();
    let layout = layout();

    let press = surface.apply_layout_action(
        &layout,
        TextSurfaceLayoutAction::PointerPress {
            point: TextSurfacePoint::new(26, 8),
            extend_selection: false,
        },
    );
    let drag = surface.apply_layout_action(
        &layout,
        TextSurfaceLayoutAction::PointerDrag {
            point: TextSurfacePoint::new(34, 8),
        },
    );
    let release = surface.apply_layout_action(&layout, TextSurfaceLayoutAction::PointerRelease);

    assert!(press.handled);
    assert!(drag.handled);
    assert!(release.handled);
    assert_eq!("日本".len(), drag.state.text_area.selection.start);
    assert_eq!("日本⭐️".len(), drag.state.text_area.selection.end);
    let frame = surface.frame(&layout);
    assert_eq!(UiTextSelectionRange::new(2, 3), frame.selection.range);
    assert_eq!(
        vec![UiRect::new(
            GRAPHEME_WIDTH as i32 * 2,
            0,
            GRAPHEME_WIDTH,
            LINE_HEIGHT
        )],
        frame.selection.rects
    );
    assert!(matches!(
        drag.events.as_slice(),
        [TextSurfaceEvent::SelectionChanged {
            selection_start,
            selection_end,
        }] if *selection_start == "日本".len() && *selection_end == "日本⭐️".len()
    ));
}

#[test]
fn disabled_and_unanchored_layout_actions_fail_closed_without_state_mutation() {
    let text = "日本⭐️A";
    let mut disabled_surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("disabled-editor").value(text).disabled(true),
        vec![UiTextSpan::plain(text)],
        TextSurfaceViewport::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT),
    ));
    let layout = layout();

    let scroll = disabled_surface.apply_action(TextSurfaceAction::ScrollBy {
        delta_x: 3,
        delta_y: 17,
    });
    let context = disabled_surface.apply_action(TextSurfaceAction::RequestContextTarget {
        selection: UiTextSelectionRange::new(1, 2),
    });
    let press = disabled_surface.apply_layout_action(
        &layout,
        TextSurfaceLayoutAction::PointerPress {
            point: TextSurfacePoint::new(26, 8),
            extend_selection: false,
        },
    );

    assert!(!scroll.handled);
    assert!(!context.handled);
    assert!(!press.handled);
    assert_eq!(0, disabled_surface.state().scroll_x);
    assert_eq!(0, disabled_surface.state().scroll_y);

    let mut enabled = surface();
    let drag = enabled.apply_layout_action(
        &layout,
        TextSurfaceLayoutAction::PointerDrag {
            point: TextSurfacePoint::new(34, 8),
        },
    );
    let release = enabled.apply_layout_action(&layout, TextSurfaceLayoutAction::PointerRelease);
    assert!(!drag.handled);
    assert!(!release.handled);
}

pub(super) fn surface() -> TextSurface {
    let text = "日本⭐️A";
    TextSurface::new(TextSurfaceProps::new(
        TextArea::new("editor").value(text).ime_enabled(true),
        vec![UiTextSpan::plain(text)],
        TextSurfaceViewport::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT),
    ))
}

pub(super) fn layout() -> TextSurfaceLayout {
    let text = "日本⭐️A";
    let byte_offsets = [0, "日".len(), "日本".len(), "日本⭐️".len(), text.len()];
    TextSurfaceLayout::from_grapheme_boxes(
        "raster:interaction:1",
        UiRect::new(0, 0, GRAPHEME_WIDTH * GRAPHEME_COUNT, LINE_HEIGHT),
        text,
        byte_offsets
            .windows(2)
            .enumerate()
            .map(|(index, offsets)| TextSurfaceGraphemeBox {
                grapheme_index: index,
                byte_start: offsets[0],
                byte_end: offsets[1],
                bounds: UiRect::new(
                    i32::try_from(index).unwrap_or(0) * GRAPHEME_WIDTH as i32,
                    0,
                    GRAPHEME_WIDTH,
                    LINE_HEIGHT,
                ),
            })
            .collect(),
    )
}
