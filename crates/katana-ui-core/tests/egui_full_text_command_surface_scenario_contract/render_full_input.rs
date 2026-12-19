use super::*;

pub(super) fn render(
    context: &egui::Context,
    root: &mut katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot,
    stage: Option<&katana_ui_core::egui::text_command_surface::FullTextCommandSurfaceRawInputStage>,
) -> String {
    let mut input = full_surface_input();
    if let Some(stage) = stage {
        stage.apply_to(&mut input);
    }
    let mut record = None;
    let mut output = context.run_ui(input, |ui| {
        record = Some(root.show(ui).expect("scenario root renders"));
    });
    output.textures_delta.clear();
    record
        .expect("scenario frame exists")
        .record()
        .record_hash()
        .to_owned()
}

pub(super) fn render_frame(
    context: &egui::Context,
    root: &mut katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot,
    mut input: egui::RawInput,
) -> katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame {
    if input.screen_rect.is_none() {
        input.screen_rect = Some(full_surface_rect());
    }
    let mut frame = None;
    let mut output = context.run_ui(input, |ui| {
        frame = Some(root.show(ui));
    });
    output.textures_delta.clear();
    frame
        .expect("scenario frame exists")
        .expect("scenario root renders")
}

pub(super) fn full_surface_input() -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(full_surface_rect()),
        ..egui::RawInput::default()
    }
}

pub(super) fn full_surface_rect() -> egui::Rect {
    egui::Rect::from_min_size(
        egui::Pos2::ZERO,
        egui::vec2(FULL_SURFACE_WIDTH as f32, FULL_SURFACE_HEIGHT as f32),
    )
}

pub(super) fn key_input(key: egui::Key) -> egui::RawInput {
    let mut input = full_surface_input();
    input.events.push(egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    });
    input
}

impl KucRootEventBatchForwarder for EventForwarder {
    type Error = ();

    fn forward_root_event_batch(
        &mut self,
        transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), Self::Error> {
        self.transport = Some(transport);
        Ok(())
    }
}

pub(super) fn render_event_count(
    context: &egui::Context,
    root: &mut katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot,
    stage: Option<&katana_ui_core::egui::text_command_surface::FullTextCommandSurfaceRawInputStage>,
) -> usize {
    let mut input = egui::RawInput::default();
    if let Some(stage) = stage {
        stage.apply_to(&mut input);
    }
    let mut frame = None;
    let mut output = context.run_ui(input, |ui| {
        frame = Some(root.show(ui).expect("scenario root renders"));
    });
    output.textures_delta.clear();
    let mut forwarder = EventForwarder { transport: None };
    frame
        .expect("scenario frame exists")
        .forward_events_once(&mut forwarder)
        .expect("opaque event forwarding succeeds")
        .event_cardinality()
}

#[test]
fn readonly_stage_does_not_change_the_closed_root_record() {
    let scenario = FullTextCommandSurfaceScenarioFactory::new()
        .issue(FullTextCommandSurfaceScenarioId::Readonly)
        .expect("readonly scenario issues");
    let stages = scenario.stages().to_vec();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(scenario.into_lease().expect("readonly lease"))
        .expect("readonly lease retains");
    let context = egui::Context::default();
    let before = render_event_count(&context, &mut root, None);
    let after = render_event_count(&context, &mut root, Some(&stages[1]));
    assert_eq!(before, 0);
    assert_eq!(after, 0);
}

#[test]
fn every_public_scenario_issues_opaque_lease_and_deterministic_stages() {
    let factory = FullTextCommandSurfaceScenarioFactory::new();
    for id in IDS {
        let scenario = factory.issue(id).expect("scenario issues");
        assert_eq!(scenario.id(), id);
        assert!(!scenario.stages().is_empty());
        let stage_counts = scenario
            .stages()
            .iter()
            .map(|stage| stage.event_count())
            .collect::<Vec<_>>();
        let second = factory.issue(id).expect("same scenario issues");
        assert_eq!(
            stage_counts,
            second
                .stages()
                .iter()
                .map(|stage| stage.event_count())
                .collect::<Vec<_>>()
        );

        let mut root = EguiTextCommandSurfaceRootFactory::new()
            .retain_with_lease(scenario.into_lease().expect("opaque lease"))
            .expect("opaque lease retains");
        let context = egui::Context::default();
        let first_hash = render(&context, &mut root, None);
        let repeat_hash = render(&context, &mut root, None);
        assert_eq!(
            first_hash, repeat_hash,
            "stage 0 must be deterministic for {id:?}"
        );
    }
}
