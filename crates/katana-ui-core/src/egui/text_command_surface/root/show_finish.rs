use super::super::types::EguiTextCommandSurfaceOutput;
use super::global_actions::KucGlobalActionEvent;
use super::root_event::{EguiTextCommandSurfaceRootEventBatch, build_event_batch};
use super::root_frame::{EguiTextCommandSurfaceRootFrame, build_frame};
use super::show_projections::RootProjectionPlans;
use super::{
    EguiTextCommandSurfaceRoot, EguiTextCommandSurfaceRootError, EguiTextCommandSurfaceRootOutput,
    interaction_locator,
};
use crate::egui::artifact_compositor::{
    ArtifactCanvasBounds, ArtifactCompositeFrame, ArtifactCompositeRequest, ArtifactCompositor,
};

struct FinishedArtifacts {
    frame: EguiTextCommandSurfaceRootFrame,
    events: EguiTextCommandSurfaceRootEventBatch,
    composite: ArtifactCompositeFrame,
    locator: interaction_locator::KucInteractionLocator,
}

impl EguiTextCommandSurfaceRoot {
    pub(super) fn finish_frame(
        &mut self,
        ui: &egui::Ui,
        mut output: EguiTextCommandSurfaceOutput,
        global_events: Vec<KucGlobalActionEvent>,
        projections: RootProjectionPlans,
    ) -> Result<EguiTextCommandSurfaceRootOutput, EguiTextCommandSurfaceRootError> {
        self.bind_output_accesskit(ui, &mut output);
        let events = self.prepare_frame_events(&mut output, global_events)?;
        let context = events.current_context();
        let bound_evidence = super::super::accesskit_evidence::bind_frame(
            output.accesskit_evidence.clone(),
            &self.identity,
            &context,
        );
        let mut plans = output.artifact_paint_plans()?;
        projections.append_to(&mut plans);
        let composite = ArtifactCompositor::compose(ArtifactCompositeRequest {
            canvas: ArtifactCanvasBounds::new(output.root_bounds),
            plans: &plans,
        })?;
        let frame = build_frame(&self.identity, self.state_revision, &output, &composite)
            .map_err(EguiTextCommandSurfaceRootError::Serialization)?;
        let locator = interaction_locator::KucInteractionLocator::from_output(
            &self.identity,
            &context,
            self.frame_serial,
            &output,
            &bound_evidence,
        );
        Ok(closed_output(
            output,
            FinishedArtifacts {
                frame,
                events,
                composite,
                locator,
            },
        ))
    }

    fn bind_output_accesskit(&mut self, ui: &egui::Ui, output: &mut EguiTextCommandSurfaceOutput) {
        let accesskit = super::super::accesskit_evidence::finish_frame(ui.ctx());
        self.global_document_focus = accesskit
            .entries
            .iter()
            .find(|entry| {
                entry.target_class
                    == super::super::accesskit_evidence::AccessKitTargetClass::TextInput
                    && entry.target_identity
                        == self.surface.text.state().text_area.state_id.as_str()
            })
            .map(|entry| entry.response_id);
        output.accesskit_evidence = accesskit.entries;
        output.accesskit_text_input_nodes = accesskit.text_input_nodes;
    }

    fn prepare_frame_events(
        &mut self,
        output: &mut EguiTextCommandSurfaceOutput,
        global_events: Vec<KucGlobalActionEvent>,
    ) -> Result<EguiTextCommandSurfaceRootEventBatch, EguiTextCommandSurfaceRootError> {
        let mut events = build_event_batch(
            output,
            self.source_address_submission_port.clone(),
            global_events,
        )
        .map_err(EguiTextCommandSurfaceRootError::Serialization)?;
        if events.has_events() {
            self.state_revision = self.state_revision.saturating_add(1);
        }
        events.set_root_metadata(&self.identity, self.state_revision);
        events.set_root_frame_serial(self.frame_serial);
        Ok(events)
    }
}

fn closed_output(
    output: EguiTextCommandSurfaceOutput,
    artifacts: FinishedArtifacts,
) -> EguiTextCommandSurfaceRootOutput {
    let artifact_order = output.artifact_order().to_vec();
    #[cfg(any(test, feature = "storybook-artifacts"))]
    let context_menu_visible = output
        .context_menu
        .as_ref()
        .is_some_and(|value| value.record.is_some() && value.artifact.is_some());
    EguiTextCommandSurfaceRootOutput {
        preview_scroll_offset: output.preview_scroll_offset(),
        preview_back_to_top_visible: output.preview_back_to_top_visible(),
        evidence_text: output.text,
        evidence_composite: artifacts.composite,
        accesskit_evidence: output.accesskit_evidence,
        accesskit_text_input_nodes: output.accesskit_text_input_nodes,
        locator: artifacts.locator,
        artifact_order,
        #[cfg(any(test, feature = "storybook-artifacts"))]
        context_menu_visible,
        frame: artifacts.frame,
        events: artifacts.events,
        #[cfg(test)]
        toolbar_record: output.toolbar.map(|value| value.record),
        #[cfg(test)]
        floating: output.floating,
        #[cfg(test)]
        context_menu_record: output.context_menu.and_then(|value| value.record),
        #[cfg(test)]
        search_record: output.search.map(|value| value.record),
    }
}
