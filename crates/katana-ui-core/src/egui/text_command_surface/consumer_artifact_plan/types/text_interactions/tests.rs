use super::*;

#[test]
fn search_navigation_keys_preserve_direction_and_shift() {
    let cases = [
        (
            ConsumerArtifactSearchNavigationKey::Enter,
            egui::Key::Enter,
            false,
        ),
        (
            ConsumerArtifactSearchNavigationKey::ArrowDown,
            egui::Key::ArrowDown,
            false,
        ),
        (
            ConsumerArtifactSearchNavigationKey::ShiftEnter,
            egui::Key::Enter,
            true,
        ),
        (
            ConsumerArtifactSearchNavigationKey::ArrowUp,
            egui::Key::ArrowUp,
            false,
        ),
    ];
    for (route, key, shift) in cases {
        let event = match route {
            ConsumerArtifactSearchNavigationKey::Enter => key_event(egui::Key::Enter, false),
            ConsumerArtifactSearchNavigationKey::ArrowDown => {
                key_event(egui::Key::ArrowDown, false)
            }
            ConsumerArtifactSearchNavigationKey::ShiftEnter => key_event(egui::Key::Enter, true),
            ConsumerArtifactSearchNavigationKey::ArrowUp => key_event(egui::Key::ArrowUp, false),
        };
        assert!(
            matches!(event, egui::Event::Key { key: actual, pressed: true, modifiers, .. } if actual == key && modifiers.shift == shift)
        );
    }
}

#[test]
fn search_navigation_rejects_a_real_frame_without_a_query_target() {
    use crate::egui::text_command_surface::{
        EguiTextCommandSurfaceRootFactory, FullTextCommandSurfaceScenarioFactory,
        FullTextCommandSurfaceScenarioId,
    };

    let scenario = FullTextCommandSurfaceScenarioFactory::new()
        .issue(FullTextCommandSurfaceScenarioId::Resting)
        .expect("scenario issues");
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(scenario.into_lease().expect("scenario lease"))
        .expect("root retains");
    let context = egui::Context::default();
    let frame_without_query = show_frame(
        &mut root,
        &context,
        raw_input(GenericInteractionClass::Search),
    )
    .expect("unfocused query frame");

    let error = finish_search_navigation(
        &mut root,
        &context,
        frame_without_query,
        ConsumerArtifactSearchNavigationKey::Enter,
    )
    .expect_err("navigation requires a query target");

    assert!(
        error
            .to_string()
            .contains("search query focus was not established")
    );
}
