type MotionCatalogueEntry = (
    FullTextCommandSurfaceScenarioId,
    FullTextCommandSurfaceRawInputStage,
    SelectionMotionTransition,
    FindMotionTransition,
    DropdownMotionTransition,
);
fn motion_catalogue() -> Vec<MotionCatalogueEntry> {
    let mut catalogue = Vec::new();
    let scenario_id = FullTextCommandSurfaceScenarioId::Resting;
    catalogue.extend(stages(scenario_id).into_iter().map(|stage| {
        (
            scenario_id,
            stage,
            SelectionMotionTransition::None,
            FindMotionTransition::None,
            DropdownMotionTransition::None,
        )
    }));
    append_find_motion(&mut catalogue);
    for scenario_id in [
        FullTextCommandSurfaceScenarioId::Context,
        FullTextCommandSurfaceScenarioId::Readonly,
        FullTextCommandSurfaceScenarioId::ResizeScrollIme,
        FullTextCommandSurfaceScenarioId::NavigationInput,
        FullTextCommandSurfaceScenarioId::WorkspaceTabs,
    ] {
        catalogue.extend(stages(scenario_id).into_iter().map(|stage| {
            (
                scenario_id,
                stage,
                SelectionMotionTransition::None,
                FindMotionTransition::None,
                DropdownMotionTransition::None,
            )
        }));
    }
    append_dropdown_motion(&mut catalogue);
    insert_selection_motion(&mut catalogue);
    catalogue.push((
        FullTextCommandSurfaceScenarioId::Resting,
        stage(Vec::new(), 1.0),
        SelectionMotionTransition::None,
        FindMotionTransition::None,
        DropdownMotionTransition::None,
    ));
    catalogue
}

fn append_find_motion(catalogue: &mut Vec<MotionCatalogueEntry>) {
    let find_stage = stage(Vec::new(), 1.0);
    catalogue.push((
        FullTextCommandSurfaceScenarioId::Find,
        find_stage.clone(),
        SelectionMotionTransition::None,
        FindMotionTransition::Begin,
        DropdownMotionTransition::None,
    ));
    catalogue.extend(std::iter::repeat_n(
        (
            FullTextCommandSurfaceScenarioId::Find,
            find_stage,
            SelectionMotionTransition::None,
            FindMotionTransition::Advance,
            DropdownMotionTransition::None,
        ),
        FIND_ADVANCE_COUNT,
    ));
}
fn insert_selection_motion(catalogue: &mut Vec<MotionCatalogueEntry>) {
    let selection_stage = stage(Vec::new(), 1.0);
    catalogue.insert(
        1,
        (
            FullTextCommandSurfaceScenarioId::Selection,
            selection_stage.clone(),
            SelectionMotionTransition::Begin,
            FindMotionTransition::None,
            DropdownMotionTransition::None,
        ),
    );
    catalogue.splice(
        2..2,
        std::iter::repeat_n(
            (
                FullTextCommandSurfaceScenarioId::Selection,
                selection_stage,
                SelectionMotionTransition::Advance,
                FindMotionTransition::None,
                DropdownMotionTransition::None,
            ),
            SELECTION_ADVANCE_COUNT,
        ),
    );
}
fn append_dropdown_motion(catalogue: &mut Vec<MotionCatalogueEntry>) {
    let dropdown_stage = stage(Vec::new(), 1.0);
    use DropdownMotionTransition::{Advance, BeginItem, BeginTrigger, None};
    for transition in [
        BeginTrigger,
        Advance,
        Advance,
        Advance,
        BeginItem,
        Advance,
        Advance,
        Advance,
        None,
    ] {
        catalogue.push((
            FullTextCommandSurfaceScenarioId::Resting,
            dropdown_stage.clone(),
            SelectionMotionTransition::None,
            FindMotionTransition::None,
            transition,
        ));
    }
}
