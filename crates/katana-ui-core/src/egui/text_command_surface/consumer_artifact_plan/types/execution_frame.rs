use super::support::map_root_error;
use super::{ConsumerArtifactPlanError, EguiTextCommandSurfaceHostRoot};
use crate::egui::text_command_surface::{
    EguiTextCommandSurfaceRootEventBatchDispatchError,
    EguiTextCommandSurfaceRootEventBatchForwardError, EguiTextCommandSurfaceRootEventTransport,
    KucRootEventBatchDispatcher, KucRootEventBatchForwarder,
};
use crate::molecule::command_chrome::{
    CommandChromeSearchEvent, CommandChromeToolbarEvent, FloatingCommandToolbarEvent,
};
use crate::molecule::selection::ContextMenuEvent;
use crate::text_surface::TextSurfaceEvent;
use std::convert::Infallible;

pub(super) struct ArtifactStageDispatcher;
impl KucRootEventBatchDispatcher for ArtifactStageDispatcher {
    type Error = Infallible;
    fn dispatch_text_events(&mut self, _: Vec<TextSurfaceEvent>) -> Result<(), Self::Error> {
        Ok(())
    }
    fn dispatch_toolbar_events(
        &mut self,
        _: Vec<CommandChromeToolbarEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
    fn dispatch_floating_events(
        &mut self,
        _: Vec<FloatingCommandToolbarEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
    fn dispatch_search_events(
        &mut self,
        _: Vec<CommandChromeSearchEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
    fn dispatch_context_menu_events(
        &mut self,
        _: Vec<ContextMenuEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
}
struct Forwarder;
impl KucRootEventBatchForwarder for Forwarder {
    type Error = String;
    fn forward_root_event_batch(
        &mut self,
        transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), Self::Error> {
        transport
            .dispatch_once(&mut ArtifactStageDispatcher)
            .map(|_| ())
            .map_err(artifact_stage_dispatch_error)
    }
}
pub(super) fn forward_stage_events(
    frame: &crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
) -> Result<(), ConsumerArtifactPlanError> {
    frame
        .forward_events_once(&mut Forwarder)
        .map(|_| ())
        .map_err(map_forwarding_error)
}
pub(super) fn show_frame(
    root: &mut EguiTextCommandSurfaceHostRoot,
    context: &egui::Context,
    input: egui::RawInput,
) -> Result<
    crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    ConsumerArtifactPlanError,
> {
    show_with_output(root, context, input).map(|(frame, _)| frame)
}

pub(super) fn show_with_output(
    root: &mut EguiTextCommandSurfaceHostRoot,
    context: &egui::Context,
    input: egui::RawInput,
) -> Result<
    (
        crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
        egui::PlatformOutput,
    ),
    ConsumerArtifactPlanError,
> {
    let mut frame = None;
    let mut output = context.run_ui(input, |ui| frame = Some(root.show(ui)));
    output.textures_delta.clear();
    frame
        .ok_or(ConsumerArtifactPlanError::MissingFrame)?
        .map_err(map_root_error)
        .map(|frame| (frame, output.platform_output))
}
pub(super) fn interaction_error(error: impl std::fmt::Display) -> ConsumerArtifactPlanError {
    ConsumerArtifactPlanError::Artifact(format!("KUC interaction protocol failed: {error}"))
}

pub(super) fn artifact_stage_dispatch_error(
    error: EguiTextCommandSurfaceRootEventBatchDispatchError<Infallible>,
) -> String {
    format!("artifact stage event dispatch failed: {error:?}")
}

pub(super) fn map_forwarding_error(
    error: EguiTextCommandSurfaceRootEventBatchForwardError<String>,
) -> ConsumerArtifactPlanError {
    ConsumerArtifactPlanError::Artifact(format!(
        "artifact stage event forwarding failed: {error:?}"
    ))
}
