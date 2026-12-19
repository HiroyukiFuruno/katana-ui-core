use crate::accessibility::AccessibilityLabel;

use crate::surface::PaintRequest;

use crate::window::{WindowConfig, WindowEvent, WindowId};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppConfig {
    pub app_id: String,
    pub persistence_path: String,
    pub locale: String,
    pub accessibility_label: AccessibilityLabel,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppHandle {
    app_id: String,
    window_ids: Vec<WindowId>,
    runtime_report: RuntimeRunReport,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AppLifecycle {
    Created,
    Started,
    Suspended,
    Resumed,
    Stopped,
    ShuttingDown,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct RuntimeRunReport {
    lifecycle_events: Vec<AppLifecycle>,
    window_events: Vec<WindowEvent>,
    paint_requests: Vec<PaintRequest>,
    redraw_requested: bool,
    shutdown_requested: bool,
}

pub trait RuntimeAdapter {
    fn run(&mut self, config: AppConfig, windows: Vec<WindowConfig>) -> AppHandle;
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Application {
    config: AppConfig,
    windows: Vec<WindowConfig>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApplicationBuilder {
    config: AppConfig,
    windows: Vec<WindowConfig>,
}

#[path = "runtime_model/app_application.rs"]
mod app_application;
