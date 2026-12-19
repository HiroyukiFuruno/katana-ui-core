use super::*;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceFloatingPresentation, EguiTextCommandSurfacePresentation,
    EguiTextCommandSurfaceSearchPresentation,
};
use katana_ui_core::text_surface::TextSurfacePresentation;

pub(super) fn synchronize(state: &mut RunHarness) -> Result<(), Box<dyn std::error::Error>> {
    let RunHarness {
        context,
        adapter,
        surface,
        style,
        selected_surface_id,
        ..
    } = state;
    let mut presentation = EguiTextCommandSurfacePresentation {
        text_state_id: Some(katana_ui_core::render_model::UiStateId::new(
            selected_surface_id.clone(),
        )),
        text: TextSurfacePresentation::from_props(surface.text().props()),
        toolbar: Some(fixtures::toolbar_presentation()),
        floating: Some(EguiTextCommandSurfaceFloatingPresentation {
            toolbar: fixtures::floating_toolbar_presentation(),
            visibility: FloatingCommandToolbarVisibility::Closed,
        }),
        search: Some(EguiTextCommandSurfaceSearchPresentation {
            state_id: fixtures::search_presentation_state_id(),
            label: "検索と置換".to_string(),
            value: fixtures::search_presentation(),
            navigation_focus_scope: Default::default(),
            query_focus_request: None,
        }),
        context_menu: None,
    };
    assert!(surface.synchronize_presentation(presentation.clone()));
    assert_eq!(
        surface.toolbar().expect("retained root toolbar").actions()[0].label_model(),
        "同期太字"
    );
    assert_eq!(
        surface
            .search_strip()
            .expect("retained search strip")
            .query_model(),
        "同期検索 ⭐️"
    );
    let (_, policy_closed) = harness::run_frame(context, adapter, surface, style, Vec::new())?;
    assert!(
        policy_closed
            .floating
            .as_ref()
            .and_then(|value| value.record.as_ref())
            .is_none(),
        "controlled closed visibility must suppress the retained floating toolbar"
    );
    presentation
        .floating
        .as_mut()
        .expect("floating presentation")
        .visibility = FloatingCommandToolbarVisibility::Visible;
    assert!(surface.synchronize_presentation(presentation));
    let (_, policy_visible) = harness::run_frame(context, adapter, surface, style, Vec::new())?;
    assert!(
        policy_visible
            .floating
            .as_ref()
            .and_then(|value| value.record.as_ref())
            .is_some(),
        "controlled visible policy must reuse the retained floating toolbar"
    );

    Ok(())
}
