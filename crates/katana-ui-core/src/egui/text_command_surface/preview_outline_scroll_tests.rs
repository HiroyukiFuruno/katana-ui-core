use super::*;

const PARTIAL_SCROLL_DELTA: f32 = 11.0;

const KEY_SCROLL_REPEATS: usize = 4;

fn partially_clipped_texture(
    operation: &crate::egui::text_surface::TextSurfacePaintOperation,
) -> bool {
    matches!(
        &operation.kind,
        crate::egui::text_surface::TextSurfacePaintOperationKind::Texture { bounds, .. }
            if bounds.y < 0 && operation.clip_bounds.y == 0
    )
}

#[test]
fn fractional_wheel_offset_snaps_before_paint_and_tree_hit_testing() {
    let context = egui::Context::default();
    let style = TextCommandSurfaceStyle::standard().expect("style");
    let active = std::rc::Rc::new(std::cell::Cell::new(true));
    let port = NavigationPort::new(&active, Port);
    let entries = (0..3)
        .map(|index| {
            NavigationEntry::new(format!("entry-{index}"), "entry", "outline entry")
                .target(NavigationTarget::new(format!("target-{index}")))
        })
        .collect::<Vec<_>>();
    let mut state = PreviewPanelState::default();
    let _ = show_frame(&context, &entries, &mut state, &style, &port, wheel(-0.5));
    assert_eq!(state.outline_scroll_offset(1, "outline"), 0.5);
    let _ = show_frame(&context, &entries, &mut state, &style, &port, wheel(-0.5));
    assert_eq!(state.outline_scroll_offset(1, "outline"), 1.0);
    let (_, _, submissions) = show_frame(
        &context,
        &entries,
        &mut state,
        &style,
        &port,
        primary_click(egui::pos2(OUTLINE_WIDTH / 2.0, 21.1)),
    );
    assert_eq!(submissions.len(), 1);
    assert_eq!(submissions[0].target.as_str(), "target-1");
}

#[test]
fn outline_scroll_offsets_reset_when_the_projection_identity_changes() {
    let mut state = PreviewPanelState::default();
    state.set_outline_scroll_offset(1, "outline", 22.0);
    state.set_outline_scroll_offset(1, "other", 11.0);
    assert_eq!(state.outline_scroll_offset(1, "outline"), 22.0);
    assert_eq!(state.outline_scroll_offset(1, "other"), 11.0);
    assert_eq!(state.outline_scroll_offset(2, "outline"), 0.0);
    assert_eq!(state.outline_scroll_offset(2, "other"), 0.0);
}

#[test]
fn outline_wheel_line_and_page_units_use_panel_height_and_consume_the_event() {
    let context = egui::Context::default();
    let style = TextCommandSurfaceStyle::standard().expect("style");
    let active = std::rc::Rc::new(std::cell::Cell::new(true));
    let port = NavigationPort::new(&active, Port);
    let entries = (0..6)
        .map(|index| NavigationEntry::new(format!("entry-{index}"), "entry", "outline entry"))
        .collect::<Vec<_>>();
    let mut state = PreviewPanelState::default();
    let _ = show_frame(
        &context,
        &entries,
        &mut state,
        &style,
        &port,
        wheel_with_unit(-1.0, egui::MouseWheelUnit::Line),
    );
    assert_eq!(state.outline_scroll_offset(1, "outline"), 22.0);
    assert!(context.input(|input| {
        !input
            .raw
            .events
            .iter()
            .any(|event| matches!(event, egui::Event::MouseWheel { .. }))
    }));
    let _ = show_frame(
        &context,
        &entries,
        &mut state,
        &style,
        &port,
        wheel_with_unit(-1.0, egui::MouseWheelUnit::Page),
    );
    assert_eq!(
        state.outline_scroll_offset(1, "outline"),
        22.0 + OUTLINE_HEIGHT
    );
}

#[path = "preview_outline_scroll_tests/assert_accesskit_clipped.rs"]
mod assert_accesskit_clipped;
pub(super) use assert_accesskit_clipped::expanded_entries;
