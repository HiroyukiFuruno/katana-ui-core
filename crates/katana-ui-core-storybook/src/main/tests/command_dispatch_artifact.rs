use super::*;

#[test]
fn command_dispatch_reports_missing_artifact_output_directory() {
    let missing_text_surface =
        write_text_surface_artifact(&["bin".into(), "--text-surface-artifact".into()]);
    assert!(matches!(
        missing_text_surface,
        Err(error)
            if error.contains("missing output directory for --text-surface-artifact")
    ));

    let missing_command_chrome =
        write_command_chrome_artifact(&["bin".into(), "--command-chrome-artifact".into()]);
    assert!(matches!(
        missing_command_chrome,
        Err(error)
            if error.contains("missing output directory for --command-chrome-artifact")
    ));

    let missing_text_command_root =
        write_text_command_root_artifact(&["bin".into(), "--text-command-root-artifact".into()]);
    assert!(matches!(
        missing_text_command_root,
        Err(error)
            if error.contains("missing output directory for --text-command-root-artifact")
    ));

    for command in [
        "--text-surface-artifact",
        "--command-chrome-artifact",
        "--text-command-root-artifact",
    ] {
        assert!(
            run_with(
                &args(&["bin", command]),
                ok_window_command,
                ok_modal_command
            )
            .is_err()
        );
    }
}

#[test]
fn command_dispatch_reports_artifact_writer_failures() -> Result<(), String> {
    let blocking_file = env::temp_dir().join(format!(
        "kuc-storybook-artifact-blocking-file-{}",
        process::id()
    ));
    fs::write(&blocking_file, b"not a directory").map_err(io_error_to_string)?;
    let output = blocking_file.display().to_string();

    for (writer, command, expected) in [
        (
            write_text_surface_artifact as fn(&[String]) -> Result<(), String>,
            "--text-surface-artifact",
            "failed to write TextSurface Storybook artifact",
        ),
        (
            write_command_chrome_artifact,
            "--command-chrome-artifact",
            "failed to write CommandChrome Storybook artifact",
        ),
        (
            write_text_command_root_artifact,
            "--text-command-root-artifact",
            "failed to write TextCommandRoot Storybook artifact",
        ),
    ] {
        assert!(matches!(
            writer(&args(&["bin", command, &output])),
            Err(error) if error.starts_with(expected)
        ));
    }
    for (writer, directory) in [
        (
            write_text_surface_artifact as fn(&[String]) -> Result<(), String>,
            "text-surface-success",
        ),
        (write_command_chrome_artifact, "command-chrome-success"),
        (
            write_text_command_root_artifact,
            "text-command-root-success",
        ),
    ] {
        let output = env::temp_dir()
            .join(format!("kuc-storybook-{directory}-{}", process::id()))
            .display()
            .to_string();
        writer(&args(&["bin", "artifact", &output]))?;
        fs::remove_dir_all(&output).map_err(io_error_to_string)?;
    }
    fs::remove_file(blocking_file).map_err(io_error_to_string)?;
    Ok(())
}

#[test]
fn command_dispatch_writes_artifacts_and_visual_snapshot() -> Result<(), String> {
    let directory = env::temp_dir().join(format!("kuc-storybook-cli-dispatch-{}", process::id()));
    fs::create_dir_all(&directory).map_err(io_error_to_string)?;

    for command in [
        "--text-surface-artifact",
        "--command-chrome-artifact",
        "--text-command-root-artifact",
    ] {
        let output = directory.join(command.trim_start_matches("--"));
        let output = output.display().to_string();
        let artifact_run = run_with(
            &args(&["bin", command, &output]),
            ok_window_command,
            ok_modal_command,
        );
        artifact_run?;
        assert!(
            fs::read_dir(&output)
                .map_err(io_error_to_string)?
                .next()
                .is_some(),
            "artifact route writes at least one output: {command}"
        );
    }

    let snapshot = directory.join("panel.png");
    let snapshot_argument = snapshot.display().to_string();
    let snapshot_run = run_with(
        &args(&[
            "bin",
            "--visual-snapshot",
            &snapshot_argument,
            "checkbox",
            "dark",
            "preset-1",
            "clicked",
            "12",
            "true",
        ]),
        ok_window_command,
        ok_modal_command,
    );
    snapshot_run?;
    assert!(fs::metadata(&snapshot).map_err(io_error_to_string)?.len() > 0);

    fs::remove_dir_all(directory).map_err(io_error_to_string)?;
    Ok(())
}
