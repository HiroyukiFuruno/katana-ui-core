use super::support::{append_text_surface_operations, rename_paint_style, rename_raster_style};
use super::{
    EguiTextSurfaceInputPolicy, TabStripGroupDescriptor, TabStripRenameDraft,
    TabStripRetainedError, TabStripRetainedState, TabStripText, TextAreaEvent, TextSurfaceEvent,
};
use crate::egui::text_surface::EguiTextSurfaceOutput;

impl TabStripRetainedState {
    pub(super) fn render_popup_rename(
        &mut self,
        popup_ui: &mut egui::Ui,
        draft: &mut TabStripRenameDraft,
        group: &TabStripGroupDescriptor,
        input: egui::Rect,
        on_change: bool,
        operations: &mut Vec<super::TabStripPaintOperation>,
    ) -> Result<(bool, Vec<TabStripText>), TabStripRetainedError> {
        let output = self.show_popup_rename(popup_ui, draft, input)?;
        append_text_surface_operations(operations, &output.artifact.paint_plan);
        self.record_popup_rename_start(popup_ui, draft, group);
        Ok(Self::popup_rename_changes(
            popup_ui,
            draft,
            &output.events,
            on_change,
        ))
    }
    fn show_popup_rename(
        &mut self,
        popup_ui: &mut egui::Ui,
        draft: &mut TabStripRenameDraft,
        input: egui::Rect,
    ) -> Result<EguiTextSurfaceOutput, TabStripRetainedError> {
        popup_ui
            .scope_builder(egui::UiBuilder::new().max_rect(input), |input_ui| {
                self.rename_adapter.show_with_input_policy(
                    input_ui,
                    &mut draft.surface,
                    &rename_raster_style(),
                    &rename_paint_style(),
                    &EguiTextSurfaceInputPolicy::default()
                        .without_context_target()
                        .with_text_input_target()
                        .with_retained_pointer_focus(),
                )
            })
            .inner
            .map_err(TabStripRetainedError::TextSurface)
    }
    fn record_popup_rename_start(
        &mut self,
        popup_ui: &egui::Ui,
        draft: &mut TabStripRenameDraft,
        group: &TabStripGroupDescriptor,
    ) {
        /* WHY: 初回の操作ツリーは公開し、rename開始は前frameで表示が確定してから仲裁する。 */
        let settled =
            popup_ui.memory(|memory| memory.areas().visible_last_frame(&popup_ui.layer_id()));
        if draft.requested_start
            && self.pending_rename_start.is_none()
            && popup_ui.is_enabled()
            && settled
        {
            if !self
                .inline_rename_consumed
                .iter()
                .any(|target| target == &group.target)
            {
                self.inline_rename_consumed.push(group.target.clone());
            }
            if let Some(port) = self.port.clone() {
                let commit = super::pass_commit::TabStripPassCommit::committed();
                commit.watch(popup_ui.ctx());
                popup_ui.ctx().request_repaint();
                self.pending_rename_start = Some(super::TabStripPendingRenameStart {
                    target: group.target.clone(),
                    correlation: self.routes.correlation_for_proposal(),
                    port,
                    commit,
                });
            }
            draft.requested_start = false;
        }
    }
    fn popup_rename_changes(
        popup_ui: &egui::Ui,
        draft: &mut TabStripRenameDraft,
        events: &[TextSurfaceEvent],
        on_change: bool,
    ) -> (bool, Vec<TabStripText>) {
        let mut closed = false;
        let mut rename_submissions = Vec::new();
        let commit = events
            .iter()
            .any(|event| matches!(event, TextSurfaceEvent::TextArea(TextAreaEvent::Submit(_))));
        let cancel = popup_ui.input(|input| {
            input.events.iter().any(|event| {
                matches!(
                    event,
                    egui::Event::Key {
                        key: egui::Key::Escape,
                        pressed: true,
                        ..
                    }
                )
            })
        });
        if on_change {
            collect_rename_changes(draft, events, &mut rename_submissions);
            if cancel || commit {
                closed = true;
            }
        } else if cancel {
            closed = true;
        } else if commit && !draft.value().is_empty() && draft.changed() {
            rename_submissions.push(TabStripText::new(draft.value()));
            closed = true;
        }
        (closed, rename_submissions)
    }
}

fn collect_rename_changes(
    draft: &mut TabStripRenameDraft,
    events: &[TextSurfaceEvent],
    names: &mut Vec<TabStripText>,
) {
    for event in events {
        if let TextSurfaceEvent::TextArea(TextAreaEvent::Change(value)) = event
            && value != &draft.initial
        {
            names.push(TabStripText::new(value));
            draft.initial.clone_from(value);
        }
    }
}
