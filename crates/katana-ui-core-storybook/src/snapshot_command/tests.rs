use super::{
    DEFAULT_PRESET_INDEX, EDGE_PRESET_INDEX, INTERACTIVE_PRESET_INDEX, SnapshotCommand,
    SnapshotRequest, snapshot_evidence, snapshot_preset_index, snapshot_request,
    visual_snapshot_error,
};
use std::error::Error;
use std::io;
use std::{env, fs, process};

#[test]
fn snapshot_preset_index_keeps_named_aliases() {
    assert_eq!(
        INTERACTIVE_PRESET_INDEX,
        snapshot_preset_index("interactive")
    );
    assert_eq!(EDGE_PRESET_INDEX, snapshot_preset_index("edge"));
}

#[test]
fn snapshot_preset_index_accepts_numeric_presets() {
    assert_eq!(5, snapshot_preset_index("5"));
    assert_eq!(6, snapshot_preset_index("preset-6"));
}

#[test]
fn snapshot_request_keeps_clicked_action_separate_from_preset() {
    let args = args(&[
        "storybook",
        "--visual-snapshot",
        "target/checkbox.png",
        "checkbox",
        "dark",
        "preset-1",
        "clicked",
    ]);

    assert_eq!(
        SnapshotRequest {
            preset_index: INTERACTIVE_PRESET_INDEX,
            clicked: true,
            scroll_y: 0,
            scrollbar_visible: true,
        },
        snapshot_request(&args)
    );
}

#[test]
fn snapshot_request_keeps_legacy_clicked_operation() {
    let args = args(&[
        "storybook",
        "--visual-snapshot",
        "target/checkbox.png",
        "checkbox",
        "dark",
        "clicked",
    ]);

    assert_eq!(
        SnapshotRequest {
            preset_index: DEFAULT_PRESET_INDEX,
            clicked: true,
            scroll_y: 0,
            scrollbar_visible: true,
        },
        snapshot_request(&args)
    );
}

#[test]
fn snapshot_request_covers_scroll_visibility_and_fallback_values() {
    let args = args(&[
        "storybook",
        "--visual-snapshot",
        "target/checkbox.png",
        "checkbox",
        "dark",
        "unknown",
        "invalid-scroll",
        "hidden",
    ]);

    assert_eq!(
        SnapshotRequest {
            preset_index: DEFAULT_PRESET_INDEX,
            clicked: false,
            scroll_y: 0,
            scrollbar_visible: false,
        },
        snapshot_request(&args)
    );
}

#[test]
fn snapshot_command_writes_clicked_and_non_clicked_pngs() -> Result<(), Box<dyn Error>> {
    let directory = env::temp_dir().join(format!("kuc-storybook-command-{}", process::id()));
    let plain = directory.join("plain.png");
    let clicked = directory.join("clicked.png");
    let plain_path = plain.to_string_lossy();
    let clicked_path = clicked.to_string_lossy();
    let plain_args = args(&[
        "storybook",
        "--visual-snapshot",
        plain_path.as_ref(),
        "checkbox",
        "dark",
        "preset-1",
        "12",
        "off",
    ]);
    let clicked_args = args(&[
        "storybook",
        "--visual-snapshot",
        clicked_path.as_ref(),
        "checkbox",
        "dark",
        "preset-1",
        "clicked",
        "12",
        "true",
    ]);

    SnapshotCommand::save_snapshot(&plain_args)?;
    SnapshotCommand::save_snapshot(&clicked_args)?;

    assert!(fs::metadata(&plain)?.len() > 0);
    assert!(fs::metadata(&clicked)?.len() > 0);
    fs::remove_dir_all(directory)?;
    Ok(())
}

#[test]
fn snapshot_errors_preserve_operation_context() {
    let missing = env::temp_dir().join(format!("kuc-storybook-missing-evidence-{}", process::id()));
    let missing_error = snapshot_evidence(&missing, "inspect failed");
    assert!(matches!(
        missing_error,
        Err(error) if error.starts_with("inspect failed:")
    ));

    let directory = env::temp_dir();
    let prepare_error = SnapshotCommand::prepare(&directory, "prepare failed");
    assert!(
        prepare_error.is_err(),
        "directory cannot be removed as a file"
    );
    assert!(matches!(
        prepare_error,
        Err(error) if error.starts_with("prepare failed:")
    ));
    assert!(
        visual_snapshot_error(image::ImageError::IoError(io::Error::other("write failed")))
            .starts_with("failed to write visual snapshot:")
    );
}

fn args(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_string()).collect()
}
