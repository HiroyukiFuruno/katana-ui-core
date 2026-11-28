use katana_ui_core::{
    atom::{TextArea, TextAreaNewlineKey, TextAreaSubmitKey},
    render_model::UiTextSpan,
    text_surface::{TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport},
};

#[test]
fn legacy_controlled_presentation_without_input_policy_keeps_default_enter_behavior()
-> Result<(), Box<dyn std::error::Error>> {
    let props = TextSurfaceProps::new(
        TextArea::new("legacy").value("body"),
        Vec::<UiTextSpan>::new(),
        TextSurfaceViewport::new(0, 0, 320, 180),
    );
    let presentation = TextSurfacePresentation::from_props(&props);
    let mut wire = serde_json::to_value(&presentation)?;
    wire.as_object_mut()
        .ok_or("presentation object missing")?
        .remove("input_policy");
    let decoded: TextSurfacePresentation = serde_json::from_value(wire)?;
    assert_eq!(decoded.input_policy.submit_key, TextAreaSubmitKey::Enter);
    assert_eq!(
        decoded.input_policy.newline_key,
        TextAreaNewlineKey::ShiftEnter
    );
    assert_eq!(decoded.value, presentation.value);
    Ok(())
}
