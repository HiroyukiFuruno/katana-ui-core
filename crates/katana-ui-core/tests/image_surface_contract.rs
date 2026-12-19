use katana_ui_core::atom::ImageSurface;

use katana_ui_core::render_model::{
    UiCommonProps, UiImageSurfaceFit, UiImageSurfaceHighlight, UiImageSurfaceProps,
    UiImageSurfaceRenderPlan, UiImageSurfaceTransform, UiImageSurfaceValidationError, UiNode,
    UiNodeKind, UiRect, UiTree, UiTreeSemantics,
};

#[test]
fn image_surface_validation_and_display_cover_all_failure_kinds() {
    let cases = [
        (
            UiImageSurfaceProps::new("", 1, 1, vec![0; 4]),
            "image surface fingerprint is empty",
        ),
        (
            UiImageSurfaceProps::new("zero", 0, 1, Vec::new()),
            "image surface extent must be non-zero",
        ),
        (
            UiImageSurfaceProps::new("overflow", u32::MAX, u32::MAX, Vec::new()),
            "rgba length overflow for image surface extent 4294967295x4294967295",
        ),
    ];

    for (result, message) in cases {
        assert!(result.is_err(), "surface must be rejected");
        let Err(error) = result else {
            continue;
        };
        assert_eq!(message, error.to_string());
    }
}

#[test]
fn image_surface_fit_variants_and_invalid_exact_dimensions_are_typed() {
    assert_eq!(
        [
            UiImageSurfaceFit::Original,
            UiImageSurfaceFit::Contain,
            UiImageSurfaceFit::Cover,
            UiImageSurfaceFit::Stretch,
        ],
        [
            UiImageSurfaceFit::Original,
            UiImageSurfaceFit::default(),
            UiImageSurfaceFit::Cover,
            UiImageSurfaceFit::Stretch,
        ]
    );

    let props = UiImageSurfaceProps::new("surface", 1, 1, vec![0; 4]);
    assert!(props.is_ok(), "valid surface");
    let Ok(props) = props else {
        return;
    };
    let props = props.display_size_exact(f32::NAN, -1.0);
    assert_eq!(0, props.display_width);
    assert_eq!(0, props.display_height);
    assert_eq!(0, props.display_width_milli);
    assert_eq!(0, props.display_height_milli);
}

#[test]
fn image_surface_zoom_factor_has_a_nonzero_lower_bound() {
    assert_eq!(0.01, UiImageSurfaceTransform::new(0, 0, 0).zoom_factor());
    assert_eq!(1.75, UiImageSurfaceTransform::new(175, 0, 0).zoom_factor());
}

#[path = "image_surface_contract/surface_image_rgba.rs"]
mod surface_image_rgba;
