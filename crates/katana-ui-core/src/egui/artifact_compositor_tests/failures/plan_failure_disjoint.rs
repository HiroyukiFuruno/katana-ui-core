use super::*;

#[test]
fn public_api_composes_source_plan_clip_empty_area_without_failure() {
    let mut source = source_address_plan(SourceAddressPaintOperationKind::Fill {
        bounds: UiRect::new(CANVAS_X, CANVAS_Y, ONE_PIXEL, ONE_PIXEL),
        color_rgba: [255, 255, 255, 255],
    });
    source.operations[0].clip_bounds = UiRect::new(100, 100, ONE_PIXEL, ONE_PIXEL);
    let Some(frame) = require_ok(
        ArtifactCompositor::compose(ArtifactCompositeRequest {
            canvas: ArtifactCanvasBounds::new(UiRect::new(
                CANVAS_X,
                CANVAS_Y,
                SURFACE_WIDTH,
                SURFACE_HEIGHT,
            )),
            plans: &[ArtifactPaintPlanRef::SourceAddress(&source)],
        }),
        "no-op clip should preserve previous pixels",
    ) else {
        return;
    };
    assert_eq!(frame.rgba_pixels, vec![0; 16]);
}

#[test]
fn composite_error_messages_preserve_typed_failure_context() {
    let cases = [
        (
            ArtifactCompositeError::ZeroCanvas,
            "artifact canvas must have non-zero dimensions",
        ),
        (
            ArtifactCompositeError::Overflow {
                context: "indexing",
            },
            "artifact arithmetic overflow while indexing",
        ),
        (
            ArtifactCompositeError::ZeroTexture {
                identity: "texture-a".to_owned(),
            },
            "artifact texture `texture-a` has zero dimensions",
        ),
        (
            ArtifactCompositeError::TextureByteLength {
                identity: "texture-b".to_owned(),
                expected: 8,
                actual: 4,
            },
            "artifact texture `texture-b` has 4 RGBA bytes; expected 8",
        ),
        (
            ArtifactCompositeError::TexturePixelRange {
                identity: "texture-c".to_owned(),
                start: 4,
                end: 8,
                actual: 4,
            },
            "artifact texture `texture-c` cannot provide RGBA range 4..8 from 4 bytes",
        ),
        (
            ArtifactCompositeError::Serialization("unsupported map key".to_owned()),
            "artifact plan serialization failed: unsupported map key",
        ),
    ];
    for (error, expected) in cases {
        assert_eq!(error.to_string(), expected);
    }
}

#[test]
fn artifact_plan_serialization_fails_closed_for_unsupported_json_map_keys() {
    let unsupported_json_key = std::collections::BTreeMap::from([((1_u8, 2_u8), 3_u8)]);
    let Some(error) = require_err(
        super::super::artifact_compositor_hash::serialize_value(&unsupported_json_key),
        "JSON object keys must not silently accept tuple semantics",
    ) else {
        return;
    };
    assert!(
        matches!(error, ArtifactCompositeError::Serialization(message) if message.contains("key must be a string"))
    );
}

#[test]
fn every_clipped_plan_skips_a_disjoint_operation() {
    let far_clip = UiRect::new(100, 100, ONE_PIXEL, ONE_PIXEL);
    let mut text = text_plan(TextSurfacePaintOperationKind::Fill {
        bounds: UiRect::new(CANVAS_X, CANVAS_Y, ONE_PIXEL, ONE_PIXEL),
        color_rgba: [255, 0, 0, 255],
    });
    text.operations[0].clip_bounds = far_clip;
    let mut source = source_address_plan(SourceAddressPaintOperationKind::Fill {
        bounds: UiRect::new(CANVAS_X, CANVAS_Y, ONE_PIXEL, ONE_PIXEL),
        color_rgba: [255, 0, 0, 255],
    });
    source.operations[0].clip_bounds = far_clip;
    let mut status = status_bar_plan(StatusBarPaintOperationKind::Fill {
        bounds: UiRect::new(CANVAS_X, CANVAS_Y, ONE_PIXEL, ONE_PIXEL),
        color_rgba: [255, 0, 0, 255],
    });
    status.operations[0].clip_bounds = far_clip;
    let mut diagnostics = diagnostics_list_plan(DiagnosticsListPaintOperationKind::Fill {
        bounds: UiRect::new(CANVAS_X, CANVAS_Y, ONE_PIXEL, ONE_PIXEL),
        color_rgba: [255, 0, 0, 255],
    });
    diagnostics.operations[0].clip_bounds = far_clip;
    let mut chrome = chrome_plan(CommandChromePaintOperationKind::Fill {
        bounds: UiRect::new(CANVAS_X, CANVAS_Y, ONE_PIXEL, ONE_PIXEL),
        color_rgba: [255, 0, 0, 255],
    });
    chrome.surface_bounds = UiRect::new(CANVAS_X, CANVAS_Y, SURFACE_WIDTH, SURFACE_HEIGHT);
    chrome.operations[0].clip_bounds = far_clip;
    let mut context = context_menu_plan(ContextMenuPaintOperationKind::Fill {
        bounds: UiRect::new(CANVAS_X, CANVAS_Y, ONE_PIXEL, ONE_PIXEL),
        color_rgba: [255, 0, 0, 255],
    });
    context.operations[0].clip_bounds = far_clip;
    let plans = [
        ArtifactPaintPlanRef::TextSurface(&text),
        ArtifactPaintPlanRef::SourceAddress(&source),
        ArtifactPaintPlanRef::StatusBar(&status),
        ArtifactPaintPlanRef::DiagnosticsList(&diagnostics),
        ArtifactPaintPlanRef::CommandChrome(&chrome),
        ArtifactPaintPlanRef::ContextMenu(&context),
    ];
    assert_disjoint_clips_are_ignored(&plans);
}

pub(super) fn assert_disjoint_clips_are_ignored(plans: &[ArtifactPaintPlanRef<'_>]) {
    let Some(frame) = require_ok(
        ArtifactCompositor::compose(ArtifactCompositeRequest {
            canvas: ArtifactCanvasBounds::new(UiRect::new(
                CANVAS_X,
                CANVAS_Y,
                SURFACE_WIDTH,
                SURFACE_HEIGHT,
            )),
            plans,
        }),
        "disjoint clips must be ignored for every clipped plan",
    ) else {
        return;
    };
    assert_eq!(frame.non_transparent_pixel_count, 0);
    assert!(frame.rgba_pixels.iter().all(|value| *value == 0));
}
