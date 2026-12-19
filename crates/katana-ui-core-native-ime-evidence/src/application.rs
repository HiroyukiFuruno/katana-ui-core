mod ime;

mod artifact;

mod deadline;

mod input_method_binding;

use crate::{NativeTranscript, RunnerOptions, renderer::RootRenderer};

use egui_winit::State;

use katana_ui_core::egui::text_command_surface::{
    KucNativeUnicodeEvidenceFrame, KucNativeUnicodeEvidenceSession,
};

use std::{
    io::Write,
    path::PathBuf,
    time::{Duration, Instant},
};

use winit::{
    application::ApplicationHandler,
    event::{Ime, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoopProxy},
    window::{Window, WindowAttributes, WindowId},
};

const WINDOW_WIDTH: f64 = 640.0;

const WINDOW_HEIGHT: f64 = 240.0;

pub(super) struct NativeApplication {
    pub transcript: NativeTranscript,
    pub output: PathBuf,
    window: Option<Window>,
    egui_state: Option<State>,
    session: KucNativeUnicodeEvidenceSession,
    last_frame: Option<KucNativeUnicodeEvidenceFrame>,
    pub(super) artifact_written: bool,
    pub(super) session_error: Option<String>,
    started: Instant,
    timeout: Duration,
    pub(super) timed_out: bool,
    pub(super) window_error: Option<winit::error::OsError>,
    window_id: Option<WindowId>,
    proxy: EventLoopProxy<egui_winit::accesskit_winit::Event>,
    input_method_binding: input_method_binding::InputMethodBinding,
}

#[path = "application/capture_frame.rs"]
mod capture_frame;

#[path = "application/application_native.rs"]
mod application_native;
