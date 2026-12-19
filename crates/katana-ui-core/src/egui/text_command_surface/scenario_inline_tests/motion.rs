#[derive(Default)]
struct DropdownMotionObservation {
    dropdown_opened: bool,
    item_activated: bool,
    dropdown_closed: bool,
    settled_after_selection: bool,
    visible_dropdown_pixel_hash: Option<String>,
}

impl DropdownMotionObservation {
    fn observe(
        &mut self,
        frame: &FullTextCommandSurfaceMotionFrame,
        output: &crate::egui::text_command_surface::EguiTextCommandSurfaceRootOutput,
    ) {
        self.observe_foreground(frame, output);
        self.observe_events(output);
        self.observe_settled(frame, output);
    }
    fn observe_foreground(
        &mut self,
        frame: &FullTextCommandSurfaceMotionFrame,
        output: &crate::egui::text_command_surface::EguiTextCommandSurfaceRootOutput,
    ) {
        if matches!(
            frame.dropdown_transition,
            DropdownMotionTransition::BeginItem
        ) {
            let dropdown = output
                .toolbar_record
                .as_ref()
                .and_then(|toolbar| toolbar.dropdown.as_ref())
                .expect("the KUC foreground dropdown is visible before item selection");
            assert_eq!(dropdown.items.len(), GENERIC_LANGUAGE_CHOICE_LABELS.len());
            self.visible_dropdown_pixel_hash = Some(output.evidence_composite.pixel_hash.clone());
        }
    }
    fn observe_events(
        &mut self,
        output: &crate::egui::text_command_surface::EguiTextCommandSurfaceRootOutput,
    ) {
        let (toolbar_events, _) = output
            .events()
            .detach_command_events()
            .expect("the root event batch is consumed once per motion frame");
        for event in toolbar_events {
            match event {
                CommandChromeToolbarEvent::DropdownOpened { action_id, .. }
                    if action_id.as_str() == "kuc.rich.block-code" =>
                {
                    self.dropdown_opened = true;
                }
                CommandChromeToolbarEvent::DropdownItemActivated { action_id, item_id }
                    if action_id.as_str() == "kuc.rich.block-code"
                        && item_id.as_str() == "kuc.generic-language-00" =>
                {
                    self.item_activated = true;
                }
                CommandChromeToolbarEvent::DropdownClosed { action_id, reason }
                    if action_id.as_str() == "kuc.rich.block-code"
                        && reason == CommandChromeDropdownCloseReason::ItemActivated =>
                {
                    self.dropdown_closed = true;
                }
                _ => {}
            }
        }
    }
    fn observe_settled(
        &mut self,
        frame: &FullTextCommandSurfaceMotionFrame,
        output: &crate::egui::text_command_surface::EguiTextCommandSurfaceRootOutput,
    ) {
        if self.item_activated
            && matches!(frame.dropdown_transition, DropdownMotionTransition::None)
            && frame.scenario_id() == FullTextCommandSurfaceScenarioId::Resting
        {
            assert!(
                output
                    .toolbar_record
                    .as_ref()
                    .and_then(|toolbar| toolbar.dropdown.as_ref())
                    .is_none(),
                "the next retained frame must not keep the selected dropdown visible"
            );
            assert_ne!(
                self.visible_dropdown_pixel_hash.as_deref(),
                Some(output.evidence_composite.pixel_hash.as_str()),
                "the KUC composite must retain visible foreground dropdown pixels"
            );
            self.settled_after_selection = true;
        }
    }
    fn assert_complete(&self) {
        assert!(
            self.dropdown_opened,
            "trigger release must emit an opening event"
        );
        assert!(
            self.item_activated,
            "item release must activate the first generic choice"
        );
        assert!(
            self.dropdown_closed,
            "item activation must emit the KUC-owned ItemActivated close event"
        );
        assert!(
            self.settled_after_selection,
            "the following frame must prove the foreground dropdown has closed"
        );
        assert!(
            self.visible_dropdown_pixel_hash.is_some(),
            "the foreground dropdown frame must have KUC-owned raster evidence"
        );
    }
}

#[path = "motion/motion_kuc_plan.rs"]
mod motion_kuc_plan;
