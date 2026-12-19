use super::*;

use crate::egui::text_command_surface::TabStripTabCapabilities;

const GROUP_POPUP_ANCHOR: egui::Pos2 = egui::pos2(10.0, 10.0);

#[test]
fn render_overlay_group_popup_with_swatch_entries_renders_prefix_and_menu() {
    let mut state = build_state();
    let projection = TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"corr"))
        .group(
            TabStripGroupDescriptor::new(
                TabStripGroupTarget::from_opaque_bytes(b"group-with-swatch"),
                TabStripText::new("group"),
            )
            .capabilities(TabStripGroupCapabilities::new().menu_available(true))
            .swatch(TabStripSwatchDescriptor::new(
                TabStripSwatchTarget::from_opaque_bytes(b"swatch"),
                RgbaColor::new(1, 2, 3, 255),
            ))
            .popup(
                TabStripGroupPopupPresentation::new().entry(TabStripMenuEntry::action(
                    TabStripText::new("action"),
                    TabStripText::new("action"),
                    TabStripMenuOperation::RequestClose,
                )),
            ),
        );

    state.overlay = TabStripOverlayState::GroupPopup {
        path: "root-group-0".to_string(),
        anchor: egui::pos2(12.0, 12.0),
        submenu_path: Vec::new(),
        rename: None,
    };

    let context = egui::Context::default();
    let Some(plan) = render_overlay_frame(
        &context,
        &mut state,
        &projection,
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(220.0, 140.0),
            )),
            ..Default::default()
        },
    )
    .expect("group popup with swatch should render") else {
        panic!("expected overlay plan");
    };
    assert!(plan.surface_bounds.width > 0);
    assert!(plan.surface_bounds.height > 0);
}

#[test]
fn render_overlay_propagates_real_missing_port_after_pointer_press_and_release() {
    let projection = missing_port_overlay_projection();
    let mut state = build_state_from_lease(TabStripProjectionLease::new(
        missing_port_overlay_projection(),
    ));
    open_missing_port_overlay(&mut state);

    let context = egui::Context::default();
    let first = render_overlay_frame(&context, &mut state, &projection, overlay_input(Vec::new()))
        .expect("initial overlay frame should render")
        .expect("initial overlay should remain open");
    let pointer = first_overlay_row_center(&first);

    settle_missing_port_overlay(&context, &mut state, &projection, pointer);

    render_overlay_frame(
        &context,
        &mut state,
        &projection,
        overlay_input(vec![
            egui::Event::PointerMoved(pointer),
            egui::Event::PointerButton {
                pos: pointer,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ]),
    )
    .expect("pointer press should be retained until release")
    .expect("overlay should remain open after press");

    assert!(matches!(
        render_overlay_frame(
            &context,
            &mut state,
            &projection,
            overlay_input(vec![
                egui::Event::PointerMoved(pointer),
                egui::Event::PointerButton {
                    pos: pointer,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: egui::Modifiers::NONE
                },
            ])
        ),
        Err(TabStripRetainedError::MissingPort)
    ));
}

fn settle_missing_port_overlay(
    context: &egui::Context,
    state: &mut TabStripRetainedState,
    projection: &TabStripProjection,
    pointer: egui::Pos2,
) {
    for _ in 0..2 {
        render_overlay_frame(context, state, projection, overlay_input(Vec::new()))
            .expect("overlay should remain open while settling");
    }
    assert!(
        context
            .layer_id_at(pointer)
            .is_some_and(|layer| layer.order == egui::Order::Foreground)
    );
}

fn missing_port_overlay_projection() -> TabStripProjection {
    TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"corr")).tab(
        TabStripTabDescriptor::new(
            TabStripTabTarget::from_opaque_bytes(b"tab-with-missing-port-overlay"),
            TabStripText::new("tab"),
        )
        .capabilities(TabStripTabCapabilities::new().closeable(true))
        .context_menu(
            crate::egui::text_command_surface::TabStripContextMenuPresentation::new().entry(
                TabStripMenuEntry::action(
                    TabStripText::new("close"),
                    TabStripText::new("close"),
                    TabStripMenuOperation::RequestClose,
                ),
            ),
        ),
    )
}

#[path = "group_popup/overlay_popup_group.rs"]
mod overlay_popup_group;
use overlay_popup_group::open_missing_port_overlay;
