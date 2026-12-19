use super::*;

impl NativeApplication {
    pub(in super::super) fn new(
        options: RunnerOptions,
        session: KucNativeUnicodeEvidenceSession,
        started: Instant,
        proxy: EventLoopProxy<egui_winit::accesskit_winit::Event>,
    ) -> Self {
        let platform = std::env::consts::OS.to_owned();
        Self {
            output: options.output.clone(),
            transcript: NativeTranscript {
                schema_version: "kuc.native-ime-evidence.v1".into(),
                revision: options.revision.clone(),
                challenge: options.challenge.clone(),
                run_id: options.run_id.clone(),
                producer_id: options.producer_id.clone(),
                runner_id: options.runner_id.clone(),
                platform,
                ..Default::default()
            },
            window: None,
            egui_state: None,
            session,
            last_frame: None,
            artifact_written: false,
            session_error: None,
            started,
            timeout: options.timeout,
            timed_out: false,
            window_error: None,
            window_id: None,
            proxy,
            input_method_binding: input_method_binding::InputMethodBinding::default(),
        }
    }
}

impl ApplicationHandler<egui_winit::accesskit_winit::Event> for NativeApplication {
    fn user_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        event: egui_winit::accesskit_winit::Event,
    ) {
        if self.window_id != Some(event.window_id) {
            return;
        }
        if let egui_winit::accesskit_winit::WindowEvent::ActionRequested(request) =
            event.window_event
            && let Some(state) = &mut self.egui_state
        {
            state.on_accesskit_action_request(request);
        }
        if !self.capture_frame() {
            event_loop.exit();
        }
    }
    fn new_events(&mut self, event_loop: &ActiveEventLoop, _cause: winit::event::StartCause) {
        if self.started.elapsed() >= self.timeout() {
            self.timed_out = true;
            event_loop.exit();
        }
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        event_loop.set_control_flow(ControlFlow::WaitUntil(self.started + self.timeout()));
        if self.window.is_some() {
            return;
        }
        let attrs = WindowAttributes::default()
            .with_visible(false)
            .with_title("KUC native IME evidence")
            .with_inner_size(winit::dpi::LogicalSize::new(WINDOW_WIDTH, WINDOW_HEIGHT));
        let window = match event_loop.create_window(attrs) {
            Ok(window) => window,
            Err(error) => {
                self.window_error = Some(error);
                event_loop.exit();
                return;
            }
        };
        let ctx = self.session.context();
        let mut state = State::new(ctx, egui::ViewportId::ROOT, &window, None, None, None);
        state.init_accesskit(event_loop, &window, self.proxy.clone());
        state.egui_ctx().set_fonts(egui::FontDefinitions::default());
        /* WHY: OS の preedit 配信を開始する前に実ウィンドウの IME を有効化する。 */
        window.set_ime_allowed(true);
        window.set_visible(true);
        window.request_redraw();
        self.egui_state = Some(state);
        self.window = Some(window);
        self.window_id = self.window.as_ref().map(Window::id);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if self.window_id != Some(id) {
            return;
        }
        let is_redraw = matches!(&event, WindowEvent::RedrawRequested);
        if !self.prepare_native_ime_event(&event) {
            event_loop.exit();
            return;
        }
        let Some(window) = self.window.as_ref() else {
            return;
        };
        {
            if let Some(state) = &mut self.egui_state {
                state.set_allow_ime(true);
                let _ = state.on_window_event(window, &event);
            }
        }
        match event {
            WindowEvent::RedrawRequested => {
                if !self.capture_frame() || self.artifact_written {
                    event_loop.exit();
                }
                if self.transcript.egui_frames == 1 {
                    eprintln!(
                        "native-ready pid={} inputmethod=unbound width={} height={}",
                        std::process::id(),
                        WINDOW_WIDTH as u32,
                        WINDOW_HEIGHT as u32
                    );
                    let _ = std::io::stderr().flush();
                }
            }
            WindowEvent::Ime(Ime::Preedit(text, _)) => self.record_preedit(event_loop, text),
            WindowEvent::Ime(Ime::Commit(text)) => self.record_commit(event_loop, text),
            WindowEvent::CloseRequested => event_loop.exit(),
            _ => {}
        }
        if !is_redraw && let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
    }
}

impl NativeApplication {
    pub(super) fn timeout(&self) -> Duration {
        self.timeout
    }
}
