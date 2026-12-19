use super::*;

#[test]
fn every_clipped_plan_propagates_surface_geometry_overflow() {
    let overflow = UiRect::new(i32::MAX, 0, 1, 1);
    let mut text = text_plan(TextSurfacePaintOperationKind::Fill {
        bounds: overflow,
        color_rgba: [0, 0, 0, 0],
    });
    text.surface_bounds = overflow;
    let mut source = source_address_plan(SourceAddressPaintOperationKind::Fill {
        bounds: overflow,
        color_rgba: [0, 0, 0, 0],
    });
    source.surface_bounds = overflow;
    let mut status = status_bar_plan(StatusBarPaintOperationKind::Fill {
        bounds: overflow,
        color_rgba: [0, 0, 0, 0],
    });
    status.surface_bounds = overflow;
    let mut diagnostics = diagnostics_list_plan(DiagnosticsListPaintOperationKind::Fill {
        bounds: overflow,
        color_rgba: [0, 0, 0, 0],
    });
    diagnostics.surface_bounds = overflow;
    let mut tab_strip = tab_strip_plan(TabStripPaintOperationKind::Fill {
        bounds: overflow,
        color_rgba: [0, 0, 0, 0],
    });
    tab_strip.surface_bounds = overflow;
    let mut chrome = chrome_plan(CommandChromePaintOperationKind::Fill {
        bounds: overflow,
        color_rgba: [0, 0, 0, 0],
    });
    chrome.surface_bounds = overflow;
    let mut context = context_menu_plan(ContextMenuPaintOperationKind::Fill {
        bounds: overflow,
        color_rgba: [0, 0, 0, 0],
    });
    context.surface_bounds = overflow;
    for plan in [
        ArtifactPaintPlanRef::TextSurface(&text),
        ArtifactPaintPlanRef::SourceAddress(&source),
        ArtifactPaintPlanRef::StatusBar(&status),
        ArtifactPaintPlanRef::DiagnosticsList(&diagnostics),
        ArtifactPaintPlanRef::TabStrip(&tab_strip),
        ArtifactPaintPlanRef::CommandChrome(&chrome),
        ArtifactPaintPlanRef::ContextMenu(&context),
    ] {
        assert_surface_geometry_overflow(plan);
    }
}

fn assert_surface_geometry_overflow(plan: ArtifactPaintPlanRef<'_>) {
    assert!(matches!(
        ArtifactCompositor::compose(ArtifactCompositeRequest {
            canvas: ArtifactCanvasBounds::new(UiRect::new(0, 0, 4, 4)),
            plans: &[plan]
        }),
        Err(ArtifactCompositeError::Overflow { .. })
    ));
}

#[test]
fn tab_strip_texture_and_rounded_chrome_propagate_blend_failures() {
    let tab_texture = tab_strip_plan(TabStripPaintOperationKind::Texture {
        bounds: UiRect::new(CANVAS_X, CANVAS_Y, ONE_PIXEL, ONE_PIXEL),
        texture: TabStripPaintTexture {
            identity: "zero-tab-texture".to_owned(),
            width: 0,
            height: 1,
            rgba_pixels: Vec::new(),
        },
    });
    assert!(matches!(
        ArtifactCompositor::compose(ArtifactCompositeRequest {
            canvas: ArtifactCanvasBounds::new(UiRect::new(
                CANVAS_X,
                CANVAS_Y,
                SURFACE_WIDTH,
                SURFACE_HEIGHT,
            )),
            plans: &[ArtifactPaintPlanRef::TabStrip(&tab_texture)]
        }),
        Err(ArtifactCompositeError::ZeroTexture { .. })
    ));
    let overflow = UiRect::new(i32::MAX, 0, 1, 1);
    let rounded = CommandChromePaintPlan {
        surface_bounds: UiRect::new(0, 0, 4, 4),
        operations: vec![CommandChromePaintOperation {
            layer: EguiCommandChromeDrawLayer::PanelFill,
            clip_bounds: UiRect::new(0, 0, 4, 4),
            kind: CommandChromePaintOperationKind::RoundedFill {
                bounds: overflow,
                color_rgba: [0, 0, 0, 0],
                radius_px: 1,
            },
        }],
    };
    assert!(matches!(
        ArtifactCompositor::compose(ArtifactCompositeRequest {
            canvas: ArtifactCanvasBounds::new(UiRect::new(0, 0, 4, 4)),
            plans: &[ArtifactPaintPlanRef::CommandChrome(&rounded)]
        }),
        Err(ArtifactCompositeError::Overflow { .. })
    ));
}

#[test]
fn canvas_byte_length_overflow_fails_before_allocation() {
    let canvas = UiRect::new(i32::MIN, i32::MIN, u32::MAX, u32::MAX);
    assert!(matches!(
        ArtifactCompositor::compose(ArtifactCompositeRequest {
            canvas: ArtifactCanvasBounds::new(canvas),
            plans: &[]
        }),
        Err(ArtifactCompositeError::Overflow {
            context: "sizing canvas RGBA bytes"
        })
    ));
}

#[path = "failures/plan_failure_disjoint.rs"]
mod plan_failure_disjoint;
