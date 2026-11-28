use super::{
    SearchResultProjection, SelectionDialogEvent, SelectionDialogOperation,
    SelectionDialogRetainedState, TextCommandSurfaceStyle, TextSurfacePaintOperation, activated,
};

impl SelectionDialogRetainedState {
    pub(super) fn search(
        &mut self,
        ui: &mut egui::Ui,
        search: &mut SearchResultProjection,
        style: &TextCommandSurfaceStyle,
        first: bool,
        operations: &mut Vec<TextSurfacePaintOperation>,
        events: &mut Vec<SelectionDialogEvent>,
    ) -> Result<(), String> {
        let allowed = !self.lease.disabled && !self.lease.readonly;
        let mode_changed = self.search_modes(ui, search, allowed, style, operations, events)?;
        let index = search
            .modes
            .iter()
            .position(|mode| mode.target == search.active_mode)
            .ok_or_else(|| "active dialog mode is absent".to_owned())?;
        let mode = &mut search.modes[index];
        self.search_query(
            ui,
            mode,
            allowed,
            first || mode_changed,
            style,
            operations,
            events,
        )?;
        self.search_filters(ui, mode, style, operations, events)?;
        self.search_options(ui, mode, allowed, style, operations, events)?;
        self.search_actions(ui, mode, style, operations, events)?;
        Ok(())
    }
    fn search_modes(
        &mut self,
        ui: &mut egui::Ui,
        search: &mut SearchResultProjection,
        allowed: bool,
        style: &TextCommandSurfaceStyle,
        operations: &mut Vec<TextSurfacePaintOperation>,
        events: &mut Vec<SelectionDialogEvent>,
    ) -> Result<bool, String> {
        let mut mode_changed = false;
        for mode in &search.modes {
            let response = self.painter.label(
                ui,
                &mode.label,
                &format!("kuc.dialog.mode.{}", mode.target.interaction_key()),
                allowed,
                true,
                mode.target == search.active_mode,
                style,
                operations,
            )?;
            if allowed && activated(ui, &response) && mode.target != search.active_mode {
                search.active_mode = mode.target.clone();
                mode_changed = true;
                self.history_traversal = None;
                self.selected = None;
                self.event(
                    events,
                    SelectionDialogOperation::ModeChanged {
                        mode: mode.target.clone(),
                    },
                );
            }
        }
        Ok(mode_changed)
    }

    fn search_query(
        &mut self,
        ui: &mut egui::Ui,
        mode: &mut super::SearchResultMode,
        allowed: bool,
        focus: bool,
        style: &TextCommandSurfaceStyle,
        operations: &mut Vec<TextSurfacePaintOperation>,
        events: &mut Vec<SelectionDialogEvent>,
    ) -> Result<(), String> {
        let target = mode.target.clone();
        let mode_key = target.interaction_key();
        let mode_presentation = self.lease.search_mode_presentation_for(&target);
        let history_policy = allowed
            && self.lease.arrow_policy(&target) == super::SearchQueryArrowKeyPolicy::History;
        let key = format!("kuc.dialog.query.{mode_key}");
        let ime_active = self.query_ime_active(ui, &key);
        let mut ordered = super::search_history::QueryHistoryInput {
            traversal: self.history_traversal.take(),
            mode: mode.clone(),
            operations: Vec::new(),
            ime_active,
        };
        let changed = self.input_ordered_presented(
            ui,
            key,
            &mode.label,
            &mut mode.query,
            style,
            super::input::InputPresentation {
                focus,
                placeholder: mode_presentation.query_hint.as_deref().unwrap_or_default(),
                invalid: false,
            },
            operations,
            history_policy.then_some(
                &mut ordered as &mut dyn crate::egui::text_surface::OrderedKeyboardInput,
            ),
        )?;
        self.history_traversal = ordered.traversal;
        if history_policy {
            for operation in ordered.operations {
                self.selected = None;
                self.event(events, operation);
            }
        } else if changed {
            self.history_traversal = None;
            self.selected = None;
            self.event(
                events,
                SelectionDialogOperation::QueryChanged {
                    mode: target.clone(),
                    value: mode.query.clone(),
                },
            );
        }
        Ok(())
    }

    fn query_ime_active(&self, ui: &egui::Ui, key: &str) -> bool {
        self.inputs
            .get(key)
            .is_some_and(|input| input.surface.state().text_area.composition.is_some())
            || ui.input(|input| {
                input
                    .events
                    .iter()
                    .any(|event| matches!(event, egui::Event::Ime(_)))
            })
    }
}
