use super::FULL_ROOT_MANIFEST_FILE_NAME;

use super::model::FullRootArtifactError;

use super::process::{VIDEO_ENCODER, VIDEO_MUXER, VIDEO_PIXEL_FORMAT};

use super::sequence::{frame_sequence_sha256, run_scripted_sequence, validate_sequence};

use super::write_artifact;

use eframe::App as _;

use eframe::egui;

use katana_ui_core::molecule::selection::ContextMenuItemKind;

use sha2::{Digest, Sha256};

use std::fs;

use std::path::{Path, PathBuf};

#[test]
fn context_menu_fixture_is_stable_and_expected() {
    let menu = super::root_app_command::context_menu_fixture();
    assert!(menu.visible);
    assert_eq!(5, menu.items.len());
    assert_eq!("save", menu.items[0].id);
    assert_eq!("format", menu.items[1].id);
    assert_eq!("copy", menu.items[2].id);
    assert_eq!("paste", menu.items[3].id);
    assert_eq!(ContextMenuItemKind::Submenu, menu.items[1].kind);
    let mut format_children = menu.items[1].children.iter().map(|item| item.id.as_str());
    assert!(format_children.any(|id| id == "format-markdown"));
    assert!(format_children.any(|id| id == "format-plain"));
    assert_eq!(ContextMenuItemKind::Action, menu.items[2].kind);
}

#[test]
fn command_root_helpers_generate_expected_events() {
    let key_event = super::key(egui::Key::Enter, egui::Modifiers::NONE);
    assert!(matches!(
        key_event,
        egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }
    ));

    let pointer_event =
        super::pointer_button(egui::pos2(5.0, 7.0), egui::PointerButton::Primary, false);
    assert!(matches!(
        pointer_event,
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        } if pos == egui::pos2(5.0, 7.0)
    ));
}

#[test]
fn command_root_app_covers_bounded_and_unbounded_frame_lifecycles()
-> Result<(), super::FullRootArtifactError> {
    for (frames, expected_remaining) in [(0, None), (1, Some(0))] {
        let mut app = super::TextCommandRootStorybookApp::new(frames)?;
        let context = egui::Context::default();
        let mut frame = eframe::Frame::_new_kittest();
        let mut output = context.run_ui(Default::default(), |ui| app.ui(ui, &mut frame));
        output.textures_delta.clear();
        assert_eq!(expected_remaining, app.frames_remaining);
    }
    Ok(())
}

const EXPECTED_MP4_FPS_NUMERATOR: u32 = 1_000;

const EXPECTED_MP4_FPS_DENOMINATOR: u32 = 180;

fn assert_mp4_format_and_decoder(manifest: &serde_json::Value, frame_count: usize) {
    assert_eq!(
        manifest["mp4"]["fps"]["numerator"],
        EXPECTED_MP4_FPS_NUMERATOR
    );
    assert_eq!(
        manifest["mp4"]["fps"]["denominator"],
        EXPECTED_MP4_FPS_DENOMINATOR
    );
    assert_eq!(manifest["mp4"]["container"], VIDEO_MUXER);
    assert_eq!(manifest["mp4"]["codec"], VIDEO_ENCODER);
    assert_eq!(manifest["mp4"]["pixel_format"], VIDEO_PIXEL_FORMAT);
    assert_eq!(manifest["mp4"]["encoder_capability_verified"], true);
    assert_eq!(manifest["mp4"]["muxer_capability_verified"], true);
    assert_eq!(manifest["mp4"]["decoder"]["verified"], true);
    assert_eq!(
        manifest["mp4"]["decoder"]["decoded_frame_count"],
        frame_count
    );
    assert_eq!(
        manifest["mp4"]["decoder"]["source_frame_hashes"],
        manifest["mp4"]["decoder"]["decoded_frame_hashes"]
    );
    assert_eq!(
        manifest["mp4"]["decoder"]["decoded_frame_hashes"]
            .as_array()
            .map(Vec::len),
        Some(frame_count)
    );
}

fn assert_mp4_bundle(output: &Path, manifest: &serde_json::Value, frame_count: usize) {
    assert!(
        manifest["mp4"]["ffmpeg_path"]
            .as_str()
            .is_some_and(|path| Path::new(path).is_absolute())
    );
    assert!(
        manifest["mp4"]["ffmpeg_version"]
            .as_str()
            .is_some_and(|version| version.starts_with("ffmpeg version "))
    );
    assert!(
        manifest["gif_path"]
            .as_str()
            .is_some_and(|path| Path::new(path).is_absolute())
    );
    assert!(
        manifest["gif_sha256"]
            .as_str()
            .is_some_and(|hash| !hash.is_empty())
    );
    assert!(output.join("motion.gif").is_file());
    for index in 0..frame_count {
        assert!(
            output
                .join(format!("frame-{index:03}.manifest.json"))
                .is_file()
        );
    }
}

#[path = "text_command_root_storybook_tests/full_root_trace.rs"]
mod full_root_trace;
