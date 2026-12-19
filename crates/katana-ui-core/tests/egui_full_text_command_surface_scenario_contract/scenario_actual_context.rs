use super::*;

#[test]
fn every_public_scenario_exposes_closed_rgba_paint_and_accesskit_records() {
    let factory = FullTextCommandSurfaceScenarioFactory::new();
    for id in IDS {
        let scenario = factory.issue(id).expect("scenario issues");
        let stage = scenario
            .stages()
            .first()
            .expect("scenario has first stage")
            .clone();
        let mut root = EguiTextCommandSurfaceRootFactory::new()
            .retain_with_lease(scenario.into_lease().expect("opaque lease"))
            .expect("opaque root retains");
        let context = egui::Context::default();
        let mut input = egui::RawInput::default();
        stage.apply_to(&mut input);
        let frame = render_frame(&context, &mut root, input);
        let record = frame.record();
        let dimensions = record.dimensions();

        assert_eq!(dimensions.width(), FULL_SURFACE_WIDTH, "{id:?} width");
        assert_eq!(dimensions.height(), FULL_SURFACE_HEIGHT, "{id:?} height");
        for (name, value) in [
            ("RGBA", record.rgba_hash()),
            ("paint plan", record.paint_plan_hash()),
            ("root", record.record_hash()),
            ("AccessKit", record.accessibility_snapshot_hash()),
        ] {
            assert!(!value.is_empty(), "{id:?} {name} record must be non-empty");
        }
    }
}

#[test]
fn selection_has_a_distinct_actual_root_and_context_stage_is_consumed() {
    let factory = FullTextCommandSurfaceScenarioFactory::new();
    let resting = factory
        .issue(FullTextCommandSurfaceScenarioId::Resting)
        .unwrap();
    let selection = factory
        .issue(FullTextCommandSurfaceScenarioId::Selection)
        .unwrap();
    let context_scenario = factory
        .issue(FullTextCommandSurfaceScenarioId::Context)
        .unwrap();

    let mut resting_root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(resting.into_lease().unwrap())
        .unwrap();
    let mut selection_root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(selection.into_lease().unwrap())
        .unwrap();
    let context_stages = context_scenario.stages().to_vec();
    let mut context_root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(context_scenario.into_lease().unwrap())
        .unwrap();
    let context = egui::Context::default();

    let resting_hash = render(&context, &mut resting_root, None);
    let selection_hash = render(&context, &mut selection_root, None);
    assert_ne!(resting_hash, selection_hash);
    let before_context = render(&context, &mut context_root, None);
    let after_context = render(&context, &mut context_root, Some(&context_stages[1]));
    assert_ne!(before_context, after_context);
}

#[test]
fn custom_router_receives_one_actual_scenario_context_without_projection_readback() {
    let contexts = Rc::new(RefCell::new(Vec::<KucRootEventBatchContext>::new()));
    let router_contexts = Rc::clone(&contexts);
    let scenario = FullTextCommandSurfaceScenarioFactory::new()
        .issue_with_router(FullTextCommandSurfaceScenarioId::Context, move |context| {
            router_contexts.borrow_mut().push(context);
            Ok(None)
        })
        .expect("custom router scenario issues");
    let stage = scenario.stages()[1].clone();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(scenario.into_lease().expect("custom router lease"))
        .expect("custom router lease retains");
    let context = egui::Context::default();

    let mut input = egui::RawInput::default();
    stage.apply_to(&mut input);
    let mut output = context.run_ui(input, |ui| {
        egui::CentralPanel::default().show(ui, |ui| {
            root.show(ui).expect("scenario root renders");
        });
    });
    output.textures_delta.clear();

    let contexts = contexts.borrow();
    assert_eq!(contexts.len(), 1);
    assert_eq!(contexts[0].state_revision(), 1);
    let debug = format!("{:?}", contexts[0]);
    assert!(!debug.contains("Generic text surface"));
    assert!(!debug.contains("kuc-scenario"));
    assert!(!debug.contains("payload"));
}

#[test]
fn issue_remains_backward_compatible_and_lease_is_one_shot() {
    let scenario = FullTextCommandSurfaceScenarioFactory::new()
        .issue(FullTextCommandSurfaceScenarioId::Resting)
        .expect("legacy scenario issues");
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(scenario.into_lease().expect("legacy lease"))
        .expect("legacy lease retains");
    let context = egui::Context::default();
    let mut output = context.run_ui(Default::default(), |ui| {
        root.show(ui).expect("legacy scenario root renders");
    });
    output.textures_delta.clear();

    let replay = FullTextCommandSurfaceScenarioFactory::new()
        .issue(FullTextCommandSurfaceScenarioId::Resting)
        .expect("replay fixture issues")
        .into_lease()
        .expect("replay lease issues");
    let mut replay_root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(replay)
        .expect("replay root retains independently");
    let duplicate = FullTextCommandSurfaceScenarioFactory::new()
        .issue(FullTextCommandSurfaceScenarioId::Resting)
        .expect("duplicate fixture issues")
        .into_lease()
        .expect("duplicate lease issues");
    let error = replay_root
        .synchronize_with_lease(duplicate)
        .expect_err("a retained revision must reject lease replay");
    assert!(matches!(
        error,
        katana_ui_core::egui::text_command_surface::
            EguiTextCommandSurfaceRootFactoryError::DuplicateLease { revision: 1 }
    ));
}
