use super::*;

impl ContextMenuStorybookState {
    pub(in super::super) fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let context = egui::Context::default();
        context.enable_accesskit();
        let raster_config = katana_ui_core::text_raster::PlatformTextRasterConfig::default();
        let mut menu_adapter = EguiContextMenuAdapter::new(raster_config)?;
        menu_adapter.synchronize_presentation(context_menu_presentation());
        Ok(Self {
            context,
            text_adapter: EguiTextSurfaceAdapter::default(),
            text_surface: text_surface_fixture::text_surface_fixture(),
            menu_adapter,
        })
    }

    pub(in super::super) fn open_pointer_menu(
        &mut self,
    ) -> Result<ContextMenuEvidence, Box<dyn std::error::Error>> {
        let anchor = pointer_anchor(
            &self.context,
            &mut self.text_adapter,
            &mut self.text_surface,
        )?;
        self.menu_adapter.request_open(anchor);
        let initial_menu = self.combined_frame(Vec::new())?;
        let record = initial_menu
            .1
            .record
            .as_ref()
            .ok_or(io::Error::other("pointer invocation did not open the menu"))?;
        compose_evidence(&initial_menu, record)
    }

    pub(in super::super) fn exercise_typeahead_disabled_and_submenu(
        &mut self,
        evidence: &mut ContextMenuEvidence,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let disabled = self.assert_typeahead()?;
        let submenu = self.assert_disabled_click(disabled)?;
        self.open_submenu_and_collect_labels(submenu, evidence)
    }

    pub(super) fn assert_typeahead(&mut self) -> Result<UiRect, Box<dyn std::error::Error>> {
        let text_before_typeahead = self.text_surface.state().text_area.value.clone();
        let first = self.combined_frame(vec![egui::Event::Text("整".to_string())])?;
        let second = self.combined_frame(vec![egui::Event::Text("形".to_string())])?;
        assert!(first.1.events.iter().any(|event| {
        matches!(event, ContextMenuEvent::TypeAheadMatched { prefix, path } if prefix == "整" && path == &vec![0])
    }));
        assert!(second.1.events.iter().any(|event| {
        matches!(event, ContextMenuEvent::TypeAheadMatched { prefix, path } if prefix == "整形" && path == &vec![0])
    }));
        let record = second
            .1
            .record
            .as_ref()
            .ok_or(io::Error::other("type-ahead closed the menu"))?;
        assert_eq!(vec![0], record.highlighted_path);
        assert!(record.focused);
        assert_eq!(
            text_before_typeahead,
            self.text_surface.state().text_area.value
        );
        let disabled = item_bounds(record, "disabled")?;
        assert!(item_bounds(record, "does-not-exist").is_err());
        Ok(disabled)
    }

    pub(super) fn assert_disabled_click(
        &mut self,
        disabled: UiRect,
    ) -> Result<UiRect, Box<dyn std::error::Error>> {
        let pressed = self.combined_frame(vec![pointer_from_bounds(disabled, true)])?;
        assert!(pressed.1.record.is_some());
        let released = self.combined_frame(vec![pointer_from_bounds(disabled, false)])?;
        assert!(released.1.events.is_empty());
        let root = released
            .1
            .record
            .as_ref()
            .ok_or(io::Error::other("disabled click closed the menu"))?;
        item_bounds(root, "code-kind").map_err(Into::into)
    }

    pub(super) fn open_submenu_and_collect_labels(
        &mut self,
        submenu: UiRect,
        evidence: &mut ContextMenuEvidence,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let _ = self.combined_frame(vec![pointer_from_bounds(submenu, true)])?;
        let released = self.combined_frame(vec![pointer_from_bounds(submenu, false)])?;
        assert!(
            released
                .1
                .events
                .iter()
                .any(|event| { matches!(event, ContextMenuEvent::SubmenuOpened { .. }) })
        );
        let nested = self.combined_frame(Vec::new())?;
        assert!(nested.1.record.as_ref().is_some_and(|record| {
            record
                .items
                .iter()
                .any(|item| item.id == "opaque-code-kind")
        }));
        evidence
            .accesskit_labels
            .extend(accesskit_labels(&nested.2));
        evidence.accesskit_labels.sort();
        evidence.accesskit_labels.dedup();
        Ok(())
    }

    pub(super) fn keyboard_and_accesskit_anchors(
        &mut self,
    ) -> Result<
        (
            TextSurfaceContextTargetAnchor,
            TextSurfaceContextTargetAnchor,
        ),
        Box<dyn std::error::Error>,
    > {
        self.focus_text_surface()?;
        let keyboard = self.text_frame(vec![shift_f10_event()])?;
        let keyboard_anchor = keyboard
            .0
            .context_target
            .ok_or(io::Error::other("keyboard did not produce an anchor"))?;
        let root_id = text_root_id(&keyboard.1)?;
        let accesskit = self.text_frame(vec![accesskit_context_event(root_id)])?;
        let accesskit_anchor = accesskit
            .0
            .context_target
            .ok_or(io::Error::other("AccessKit did not produce an anchor"))?;
        Ok((keyboard_anchor, accesskit_anchor))
    }

    pub(super) fn focus_text_surface(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let _ = self
            .text_surface
            .apply_action(TextSurfaceAction::SetFocus(true));
        self.text_frame(Vec::new()).map(|_| ())
    }

    pub(super) fn text_frame(
        &mut self,
        events: Vec<egui::Event>,
    ) -> Result<(EguiTextSurfaceOutput, egui::FullOutput), Box<dyn std::error::Error>> {
        run_text_frame(
            &self.context,
            &mut self.text_adapter,
            &mut self.text_surface,
            events,
        )
    }
}
