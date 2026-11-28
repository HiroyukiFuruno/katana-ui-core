use super::{
    SearchResultMode, SelectionDialogEvent, SelectionDialogOperation, SelectionDialogRetainedState,
    TextCommandSurfaceStyle, TextSurfacePaintOperation, activated,
};

impl SelectionDialogRetainedState {
    pub(super) fn search_submission(
        &mut self,
        ui: &mut egui::Ui,
        mode: &mut SearchResultMode,
        allowed: bool,
        style: &TextCommandSurfaceStyle,
        operations: &mut Vec<TextSurfacePaintOperation>,
        events: &mut Vec<SelectionDialogEvent>,
    ) -> Result<(bool, bool, bool, bool), String> {
        let target = mode.target.clone();
        let label = self.lease.controls.search.clone();
        let response = self.painter.label(
            ui,
            &label,
            "kuc.dialog.search",
            allowed,
            true,
            false,
            style,
            operations,
        )?;
        let search_clicked = activated(ui, &response);
        let (text_input_focused, query_focused, composition_active, ime_event) =
            self.search_input_state(ui, mode);
        let entered = text_input_focused
            && !composition_active
            && !ime_event
            && ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
        if allowed
            && entered
            && !search_clicked
            && let Some(selected) = &self.selected
            && mode
                .results
                .iter()
                .any(|row| row.target == *selected && !row.disabled)
        {
            self.event(
                events,
                SelectionDialogOperation::ResultSelected {
                    mode: target.clone(),
                    target: selected.clone(),
                },
            );
        } else if allowed && (search_clicked || entered) {
            self.event(
                events,
                SelectionDialogOperation::SearchRequested {
                    mode: target.clone(),
                },
            );
        }
        Ok((entered, query_focused, composition_active, ime_event))
    }
    fn search_input_state(
        &self,
        ui: &egui::Ui,
        mode: &SearchResultMode,
    ) -> (bool, bool, bool, bool) {
        let mode_key = mode.target.interaction_key();
        let focused_input = |key: String| {
            self.inputs
                .get(&key)
                .map(|input| &input.surface.state().text_area)
                .filter(|input| input.focused)
        };
        let focused_inputs = [
            focused_input(format!("kuc.dialog.query.{mode_key}")),
            mode.include
                .as_ref()
                .and_then(|_| focused_input(format!("kuc.dialog.filter.{mode_key}.true"))),
            mode.exclude
                .as_ref()
                .and_then(|_| focused_input(format!("kuc.dialog.filter.{mode_key}.false"))),
        ];
        let text_input_focused = focused_inputs.iter().any(Option::is_some);
        let query_focused = focused_inputs[0].is_some();
        let composition_active = focused_inputs
            .iter()
            .flatten()
            .any(|input| input.composition.is_some());
        /* WHY: 確定でcompositionが消えるframeも、Enterは変換処理にだけ渡す。 */
        let ime_event = ui.input(|input| {
            input
                .events
                .iter()
                .any(|event| matches!(event, egui::Event::Ime(_)))
        });
        (
            text_input_focused,
            query_focused,
            composition_active,
            ime_event,
        )
    }
}
