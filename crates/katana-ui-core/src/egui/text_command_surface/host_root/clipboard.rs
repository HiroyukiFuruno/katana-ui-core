use super::{EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceHostRootFrame};
use crate::atom::TextAreaAction;
use crate::text_surface::{TextSurfaceAction, TextSurfaceClipboardOperation, TextSurfaceEvent};

impl EguiTextCommandSurfaceHostRoot {
    /// Applies a host-approved clipboard response without exposing the retained document.
    pub(crate) fn apply_artifact_clipboard_response(
        &mut self,
        operation: TextSurfaceClipboardOperation,
        paste_text: Option<String>,
    ) -> Result<(), &'static str> {
        let action = match operation {
            TextSurfaceClipboardOperation::Copy => {
                if paste_text.is_some() {
                    return Err("copy response unexpectedly supplied paste text");
                }
                return Ok(());
            }
            TextSurfaceClipboardOperation::Cut => {
                if paste_text.is_some() {
                    return Err("cut response unexpectedly supplied paste text");
                }
                TextSurfaceAction::TextArea(TextAreaAction::Type(String::new()))
            }
            TextSurfaceClipboardOperation::Paste => TextSurfaceAction::TextArea(
                TextAreaAction::Type(paste_text.ok_or("paste response omitted text")?),
            ),
        };
        self.process
            .root
            .surface
            .text
            .apply_action(action)
            .handled
            .then_some(())
            .ok_or("clipboard response could not be applied")
    }
}

impl EguiTextCommandSurfaceHostRootFrame {
    /// Returns only the typed clipboard request emitted by this real root frame.
    pub(crate) fn artifact_clipboard_request(
        &self,
    ) -> Option<(TextSurfaceClipboardOperation, usize, usize)> {
        self.output.evidence_text.events.iter().find_map(|event| {
            let TextSurfaceEvent::ClipboardRequested {
                operation,
                selection_start,
                selection_end,
            } = event
            else {
                return None;
            };
            Some((*operation, *selection_start, *selection_end))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::egui::text_command_surface::{
        EguiTextCommandSurfaceRootFactory, FullTextCommandSurfaceScenarioFactory,
        FullTextCommandSurfaceScenarioId,
    };

    fn retained_root() -> EguiTextCommandSurfaceHostRoot {
        let scenario = FullTextCommandSurfaceScenarioFactory::new()
            .issue(FullTextCommandSurfaceScenarioId::Resting)
            .expect("scenario issues");
        EguiTextCommandSurfaceRootFactory::new()
            .retain_with_lease(scenario.into_lease().expect("scenario lease"))
            .expect("root retains")
    }

    fn render(
        context: &egui::Context,
        root: &mut EguiTextCommandSurfaceHostRoot,
        input: egui::RawInput,
    ) -> EguiTextCommandSurfaceHostRootFrame {
        let mut frame = None;
        crate::egui::run_ui_discard(context, input, |ui| {
            frame = Some(root.show(ui).expect("root renders"));
        });
        frame.expect("root frame")
    }

    #[test]
    fn clipboard_responses_reject_unexpected_or_missing_paste_text() {
        let mut root = retained_root();

        assert_eq!(
            root.apply_artifact_clipboard_response(
                TextSurfaceClipboardOperation::Copy,
                Some("x".to_owned())
            ),
            Err("copy response unexpectedly supplied paste text")
        );
        assert_eq!(
            root.apply_artifact_clipboard_response(
                TextSurfaceClipboardOperation::Cut,
                Some("x".to_owned())
            ),
            Err("cut response unexpectedly supplied paste text")
        );
        assert_eq!(
            root.apply_artifact_clipboard_response(TextSurfaceClipboardOperation::Paste, None),
            Err("paste response omitted text")
        );
    }

    #[test]
    fn ordinary_root_frame_does_not_claim_a_clipboard_request() {
        let context = egui::Context::default();
        let mut root = retained_root();
        let initial = render(&context, &mut root, egui::RawInput::default());
        let mut focus = initial
            .interaction_locator()
            .begin_text_focus()
            .expect("text focus starts");
        loop {
            let mut focus_input = egui::RawInput::default();
            focus
                .apply_to_raw_input_once(&mut focus_input)
                .expect("focus input applies");
            let next = render(&context, &mut root, focus_input);
            match focus
                .advance(next.interaction_locator())
                .expect("focus advances")
            {
                Some(next_focus) => focus = next_focus,
                None => break,
            }
        }
        let mut input = egui::RawInput::default();
        input
            .events
            .push(egui::Event::Text("ordinary input".to_owned()));
        let frame = render(&context, &mut root, input);
        assert!(
            !frame.output.evidence_text.events.is_empty(),
            "ordinary text input must emit a real text-surface event"
        );
        assert!(
            !frame
                .output
                .evidence_text
                .events
                .iter()
                .any(|event| matches!(event, TextSurfaceEvent::ClipboardRequested { .. }))
        );
        assert!(frame.artifact_clipboard_request().is_none());
    }
}
