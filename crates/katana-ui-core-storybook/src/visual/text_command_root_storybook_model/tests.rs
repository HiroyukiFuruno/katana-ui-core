use super::*;
#[cfg(test)]
use crate::visual::text_command_root_storybook::model::full_root::absolute_path;
#[cfg(test)]
use crate::visual::text_command_root_storybook::model::full_root::current_profile;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceRootEventBatchForwardError, EguiTextCommandSurfaceRootFactoryError,
};

#[test]
fn full_root_error_and_platform_helpers_cover_each_closed_variant() {
    for error in [
        FullRootArtifactError::Adapter("adapter".to_string()),
        FullRootArtifactError::Contract("contract".to_string()),
        FullRootArtifactError::Video("video".to_string()),
    ] {
        assert!(error.to_string().contains("full-root"));
    }

    let image =
        FullRootArtifactError::from(image::ImageError::IoError(std::io::Error::other("image")));
    assert!(image.to_string().contains("image error"));
    let io = FullRootArtifactError::from(std::io::Error::other("io"));
    assert!(io.to_string().contains("I/O error"));
    let json = serde_json::from_str::<serde_json::Value>("{")
        .err()
        .map(FullRootArtifactError::from)
        .map(|error| error.to_string());
    assert!(json.is_some_and(|error| error.contains("JSON error")));
    let root = FullRootArtifactError::from(EguiTextCommandSurfaceRootFactoryError::InvalidToken(
        "opaque",
    ));
    assert!(root.to_string().contains("adapter error"));
    let forwarding = FullRootArtifactError::from(
        EguiTextCommandSurfaceRootEventBatchForwardError::<std::convert::Infallible>::AlreadyConsumed,
    );
    assert!(forwarding.to_string().contains("forwarding failed"));

    assert_eq!(current_profile("macos"), "macos");
    assert_eq!(current_profile("windows"), "windows");
    assert_eq!(current_profile("linux"), "linux");
    assert_eq!(current_profile("other"), "unknown");
    assert_eq!(absolute_path(Path::new("opaque/path")), "opaque/path");
}
