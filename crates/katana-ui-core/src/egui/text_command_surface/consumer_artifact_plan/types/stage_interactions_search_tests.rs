use super::*;
use crate::egui::text_command_surface::{
    EguiTextCommandSurfaceRootFactory, FullTextCommandSurfaceScenarioFactory,
    FullTextCommandSurfaceScenarioId,
};

fn retained_search_root() -> EguiTextCommandSurfaceHostRoot {
    let scenario = FullTextCommandSurfaceScenarioFactory::new()
        .issue(FullTextCommandSurfaceScenarioId::Find)
        .expect("search scenario issues");
    EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(scenario.into_lease().expect("search scenario lease"))
        .expect("search root retains")
}

#[test]
fn search_navigation_stage_uses_the_real_query_input_path() {
    let mut root = retained_search_root();
    render_stage(
        &mut root,
        &egui::Context::default(),
        GenericInteractionClass::Search,
        "search-navigation",
        Some(ConsumerArtifactSearchNavigationKey::Enter),
    )
    .expect("real search query navigation stage");
}
