#![cfg(feature = "egui")]

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfacePresentation,
    EguiTextCommandSurfaceRootFactory, KucRootEventBatchContext, StatusDiagnosticsProjectionLease,
    TextCommandSurfaceStyle,
};
use katana_ui_core::molecule::{
    DiagnosticItem, DiagnosticLocation, DiagnosticSeverity, DiagnosticsList,
};
use katana_ui_core::render_model::{UiStateId, UiTextSpan};
use katana_ui_core::text_surface::{
    TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

#[path = "egui_diagnostics_retention_contract/groups.rs"]
mod groups;
#[path = "egui_diagnostics_retention_contract/retention.rs"]
mod retention;

fn diagnostics(items: impl IntoIterator<Item = DiagnosticItem>) -> DiagnosticsList {
    items
        .into_iter()
        .fold(DiagnosticsList::new("診断一覧"), |list, item| {
            list.item(item)
        })
}

fn item(id: &str, file: &str, line: u32) -> DiagnosticItem {
    DiagnosticItem::new(
        id,
        DiagnosticSeverity::Error,
        format!("診断 {id}"),
        DiagnosticLocation::new(file, line, 1),
    )
}

fn presentation() -> EguiTextCommandSurfacePresentation {
    let text = TextSurface::new(TextSurfaceProps::new(
        katana_ui_core::atom::TextArea::new("diagnostics-root").value("root"),
        Vec::<UiTextSpan>::new(),
        TextSurfaceViewport::new(0, 0, 640, 360),
    ));
    EguiTextCommandSurfacePresentation {
        text_state_id: Some(UiStateId::new("diagnostics-root")),
        text: TextSurfacePresentation::from_props(text.props()),
        toolbar: None,
        floating: None,
        search: None,
        context_menu: None,
    }
}

fn base_lease(revision: u64) -> EguiTextCommandSurfaceHostProjectionLease {
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"diagnostics-retention-root".to_vec(),
        presentation(),
        TextCommandSurfaceStyle::standard().expect("standard style"),
    )
    .expect("diagnostics root token");
    EguiTextCommandSurfaceHostProjectionLease::new(token, |_context: KucRootEventBatchContext| {
        Ok(None)
    })
}

fn lease(revision: u64, diagnostics: DiagnosticsList) -> EguiTextCommandSurfaceHostProjectionLease {
    base_lease(revision).with_status_diagnostics(
        StatusDiagnosticsProjectionLease::new().with_diagnostics_list(diagnostics),
    )
}

fn root(initial: DiagnosticsList) -> EguiTextCommandSurfaceHostRoot {
    EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1, initial))
        .expect("diagnostics root")
}

#[cfg(feature = "storybook-artifacts")]
#[path = "egui_diagnostics_retention_contract/artifact.rs"]
mod artifact;

#[path = "egui_diagnostics_retention_contract/updates.rs"]
mod updates;
