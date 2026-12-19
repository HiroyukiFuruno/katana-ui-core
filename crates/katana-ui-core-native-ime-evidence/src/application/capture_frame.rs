use super::*;

impl NativeApplication {
    pub(super) fn capture_frame(&mut self) -> bool {
        if let (Some(window), Some(state)) = (&self.window, &mut self.egui_state) {
            let raw_input = state.take_egui_input(window);
            let frame = match self.session.run_frame(raw_input) {
                Ok(frame) => frame,
                Err(error) => {
                    self.session_error = Some(error.to_string());
                    return false;
                }
            };
            self.transcript.egui_frames += 1;
            state.handle_platform_output(window, frame.platform_output.clone());
            if let Err(error) = RootRenderer::present(window, &frame) {
                self.session_error = Some(error);
                return false;
            }
            if let Some((observations, rgba_crop, hashes)) = &frame.observations {
                if observations.committed_text != self.transcript.commit
                    || frame.preedit.as_deref() != Some(self.transcript.preedit.as_str())
                {
                    self.session_error =
                        Some("native transcript does not match root observations".into());
                    return false;
                }
                if let Err(error) = self.write_artifact(observations, rgba_crop, hashes) {
                    self.session_error = Some(error);
                    return false;
                }
            }
            self.last_frame = Some(frame);
        }
        true
    }

    pub(super) fn prepare_native_ime_event(&mut self, event: &WindowEvent) -> bool {
        if let WindowEvent::Ime(Ime::Preedit(text, _)) = event
            && !text.is_empty()
        {
            let remaining = self.timeout.saturating_sub(self.started.elapsed());
            if remaining.is_zero() {
                self.timed_out = true;
                return false;
            }
            let current =
                match crate::platform::PlatformInputMethod::current_with_timeout(remaining) {
                    Ok(current) => current,
                    Err(error) => {
                        self.session_error = Some(error.to_string());
                        return false;
                    }
                };
            if let Err(error) = self.input_method_binding.observe_preedit(current.clone()) {
                self.session_error = Some(error.into());
                return false;
            }
            self.transcript.input_method = current;
        }
        if let WindowEvent::Ime(Ime::Commit(text)) = event
            && !text.is_empty()
        {
            if !self.input_method_binding.is_pinned() {
                self.session_error = Some("native commit arrived before input method pin".into());
                return false;
            }
            let remaining = self.timeout.saturating_sub(self.started.elapsed());
            if remaining.is_zero() {
                self.timed_out = true;
                return false;
            }
            let current =
                match crate::platform::PlatformInputMethod::current_with_timeout(remaining) {
                    Ok(current) => current,
                    Err(error) => {
                        self.session_error = Some(error.to_string());
                        return false;
                    }
                };
            if let Err(error) = self.input_method_binding.verify_commit(&current) {
                self.session_error = Some(error.into());
                return false;
            }
        }
        true
    }
}
