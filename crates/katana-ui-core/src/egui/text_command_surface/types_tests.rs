use super::EguiTextCommandSurfaceAdapter;
use super::EguiTextCommandSurfaceError;
use crate::egui::command_chrome::EguiCommandChromeError;
use crate::egui::context_menu::ContextMenuAdapterError;
use crate::egui::diagnostics_list::EguiDiagnosticsListError;
use crate::egui::source_address_strip::EguiSourceAddressStripError;
use crate::egui::status_bar::EguiStatusBarError;
use crate::egui::text_command_surface::TabStripProposalPortError;
use crate::egui::text_command_surface::tab_strip_retained::TabStripRetainedError;
use crate::egui::text_surface::EguiTextSurfaceError;
use crate::molecule::command_chrome::CommandChromeFamilyId;
use crate::text_raster::PlatformTextRasterConfig;

#[test]
fn with_text_raster_config_accepts_default_settings() {
    assert!(
        EguiTextCommandSurfaceAdapter::with_text_raster_config(PlatformTextRasterConfig::default())
            .is_ok()
    );
}

#[test]
fn error_variants_cover_display_conversion_and_debug() {
    assert_mount_error();
    assert_missing_theme_errors();
    assert_invalid_theme_errors();
    assert_auxiliary_child_errors();
    assert_input_child_errors();
    assert_error_conversions();
}

fn assert_mount_error() {
    let duplicate = EguiTextCommandSurfaceError::DuplicateCommandFamilyMount {
        family: CommandChromeFamilyId::default(),
    };
    assert_eq!(
        duplicate.to_string(),
        "command family is mounted in both primary and floating slots"
    );
    assert!(format!("{duplicate:?}").contains("DuplicateCommandFamilyMount"));
}

fn assert_missing_theme_errors() {
    let missing_color = EguiTextCommandSurfaceError::MissingThemeColor {
        token: "palette.text",
    };
    assert_eq!(
        missing_color.to_string(),
        "KUC theme is missing required color token: palette.text"
    );
    assert!(format!("{missing_color:?}").contains("MissingThemeColor"));

    let missing_font = EguiTextCommandSurfaceError::MissingThemeFont { token: "font.body" };
    assert_eq!(
        missing_font.to_string(),
        "KUC theme is missing required font token: font.body"
    );
    assert!(format!("{missing_font:?}").contains("MissingThemeFont"));

    let missing_spacing = EguiTextCommandSurfaceError::MissingThemeSpacing {
        token: "spacing.xs",
    };
    assert_eq!(
        missing_spacing.to_string(),
        "KUC theme is missing required spacing token: spacing.xs"
    );
    assert!(format!("{missing_spacing:?}").contains("MissingThemeSpacing"));
}

fn assert_invalid_theme_errors() {
    let invalid_font = EguiTextCommandSurfaceError::InvalidThemeFont {
        token: "font.body",
        reason: "invalid weight",
    };
    assert_eq!(
        invalid_font.to_string(),
        "KUC theme has invalid font token font.body: invalid weight"
    );
    assert!(format!("{invalid_font:?}").contains("InvalidThemeFont"));

    let invalid_spacing = EguiTextCommandSurfaceError::InvalidThemeSpacing {
        token: "spacing.md",
        reason: "zero value",
    };
    assert_eq!(
        invalid_spacing.to_string(),
        "KUC theme has invalid spacing token spacing.md: zero value"
    );
    assert!(format!("{invalid_spacing:?}").contains("InvalidThemeSpacing"));
}

fn assert_auxiliary_child_errors() {
    let source = EguiTextCommandSurfaceError::SourceAddress(
        EguiSourceAddressStripError::PaintPlanNotProduced,
    );
    assert_eq!(
        source.to_string(),
        "text-command source address failed: source-address did not produce a paint plan"
    );
    assert!(format!("{source:?}").contains("SourceAddress"));

    let diagnostics = EguiTextCommandSurfaceError::Diagnostics(EguiDiagnosticsListError::Raster(
        crate::text_raster::PlatformTextRasterError::EmptyText,
    ));
    assert!(
        diagnostics
            .to_string()
            .starts_with("text-command diagnostics failed: diagnostics raster failed:")
    );
    assert!(format!("{diagnostics:?}").contains("Diagnostics"));

    let status_bar =
        EguiTextCommandSurfaceError::StatusBar(EguiStatusBarError::PaintPlanNotProduced);
    assert_eq!(
        status_bar.to_string(),
        "text-command status bar failed: status-bar did not produce a paint plan"
    );
    assert!(format!("{status_bar:?}").contains("StatusBar"));
}

fn assert_input_child_errors() {
    let text = EguiTextCommandSurfaceError::from(EguiTextSurfaceError::FrameNotProduced);
    assert_eq!(
        text.to_string(),
        "text-command text surface failed: egui did not produce a text surface frame"
    );
    assert!(format!("{text:?}").contains("Text"));

    let chrome = EguiTextCommandSurfaceError::from(EguiCommandChromeError::ArtifactSerialization(
        "x".to_string(),
    ));
    assert_eq!(
        chrome.to_string(),
        "text-command command chrome failed: command chrome artifact serialization failed: x"
    );
    assert!(format!("{chrome:?}").contains("Chrome"));

    let context_menu = EguiTextCommandSurfaceError::from(ContextMenuAdapterError::Raster(
        crate::text_raster::PlatformTextRasterError::EmptyText,
    ));
    assert!(
        context_menu
            .to_string()
            .starts_with("text-command context menu failed: context menu raster failed:")
    );
    assert!(format!("{context_menu:?}").contains("ContextMenu"));

    let preview = EguiTextCommandSurfaceError::Preview("raster failed".to_owned());
    assert_eq!(
        preview.to_string(),
        "text-command preview failed: raster failed"
    );
    assert!(format!("{preview:?}").contains("Preview"));
    assert!(format!("{context_menu:?}").contains("ContextMenu"));

    let tab_strip = EguiTextCommandSurfaceError::from(TabStripRetainedError::Port(
        TabStripProposalPortError::Rejected,
    ));
    assert!(
        tab_strip
            .to_string()
            .starts_with("text-command tab strip failed: tab proposal forwarding failed:")
    );
    assert!(format!("{tab_strip:?}").contains("TabStrip"));
}

fn assert_error_conversions() {
    let converted_from_source =
        EguiTextCommandSurfaceError::from(EguiTextSurfaceError::FrameNotProduced);
    let converted_from_status =
        EguiTextCommandSurfaceError::from(EguiStatusBarError::PaintPlanNotProduced);
    assert!(matches!(
        converted_from_source,
        EguiTextCommandSurfaceError::Text(_)
    ));
    assert!(matches!(
        converted_from_status,
        EguiTextCommandSurfaceError::StatusBar(_)
    ));

    let converted_from_diagnostics =
        EguiTextCommandSurfaceError::from(EguiDiagnosticsListError::PaintPlanNotProduced);
    let converted_from_source_strip = EguiTextCommandSurfaceError::from(
        EguiSourceAddressStripError::TextSurface(EguiTextSurfaceError::FrameNotProduced),
    );
    assert!(matches!(
        converted_from_diagnostics,
        EguiTextCommandSurfaceError::Diagnostics(_)
    ));
    assert!(matches!(
        converted_from_source_strip,
        EguiTextCommandSurfaceError::SourceAddress(_)
    ));

    let from_tab_strip = EguiTextCommandSurfaceError::from(TabStripRetainedError::MissingRoute);
    assert!(matches!(
        from_tab_strip,
        EguiTextCommandSurfaceError::TabStrip { .. }
    ));
}
