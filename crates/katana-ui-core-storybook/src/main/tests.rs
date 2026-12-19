use super::open_window_storybook::{
    exit_code, open_modal_window_with, open_window_with, run, run_with, storybook_visual_error,
    write_command_chrome_artifact, write_text_command_root_artifact, write_text_surface_artifact,
};
use super::{
    DEFAULT_WINDOW_FRAMES, main as cli_main, minifb_error, modal_snapshot_error,
    open_window_request, resolve_storybook_page, run_steps, scenario_snapshot_error, write_json,
};

#[cfg(target_os = "linux")]
use super::open_window_storybook::{open_modal_window, open_window};

use katana_ui_core_storybook::StorybookWindowRun;

use serde::ser::{Error as _, Serialize, Serializer};

use std::cell::Cell;

use std::io;

use std::process::ExitCode;

use std::{env, fs, process};

#[test]
fn write_json_covers_success_and_contextual_failures() -> Result<(), String> {
    let directory = env::temp_dir().join(format!("kuc-storybook-json-{}", process::id()));
    let path = directory.join("report.json");
    write_json(&path, &vec!["ok"], "write failed")?;
    assert!(
        fs::read_to_string(&path)
            .map_err(io_error_to_string)?
            .contains("ok")
    );
    let missing_read = fs::read_to_string(directory.join("missing")).map_err(io_error_to_string);
    assert!(matches!(missing_read, Err(error) if !error.is_empty()));

    let serialization_error = write_json(&path, &FailingSerialize, "serialize failed");
    assert!(matches!(
        serialization_error,
        Err(error) if error.starts_with("serialize failed:")
    ));

    let missing_parent_error =
        write_json(std::path::Path::new("/"), &vec!["value"], "parent failed");
    assert_eq!(
        Err("parent failed: missing parent directory".to_string()),
        missing_parent_error
    );

    let blocking_file = directory.join("blocking");
    fs::write(&blocking_file, b"file").map_err(io_error_to_string)?;
    let create_error = write_json(
        &blocking_file.join("report.json"),
        &vec!["value"],
        "create failed",
    );
    assert!(matches!(
        create_error,
        Err(error) if error.starts_with("create failed:")
    ));

    let write_error = write_json(&directory, &vec!["value"], "write failed");
    assert!(matches!(
        write_error,
        Err(error) if error.starts_with("write failed:")
    ));
    fs::remove_dir_all(directory).map_err(io_error_to_string)?;
    Ok(())
}

struct FailingSerialize;

impl Serialize for FailingSerialize {
    fn serialize<S>(&self, _serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        Err(S::Error::custom("intentional serialization failure"))
    }
}

#[path = "tests/command_dispatch_artifact.rs"]
mod command_dispatch_artifact;

#[path = "tests/command_error_dispatch.rs"]
mod command_error_dispatch;
use command_error_dispatch::{io_error_to_string, ok_modal_command, ok_window_command};

#[path = "tests/open_window_request.rs"]
mod open_window_request;
use open_window_request::args;
