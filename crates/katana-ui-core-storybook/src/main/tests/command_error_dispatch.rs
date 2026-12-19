use super::*;

#[test]
fn resolve_storybook_page_rejects_unknown_page_without_defaulting() {
    assert_eq!(Some("progress-bar"), resolve_storybook_page("progress-bar"));
    assert_eq!(
        Some("command-chrome"),
        resolve_storybook_page("command-chrome")
    );
    assert_eq!(None, resolve_storybook_page("progress"));
}

#[test]
fn external_error_mappers_preserve_operation_context() {
    assert_eq!(
        "Failed to create window: test",
        storybook_visual_error(katana_ui_core_storybook::StorybookVisualError::from(
            minifb::Error::WindowCreate("test".to_string())
        ))
    );
    assert_eq!(
        "Failed to create window: test",
        minifb_error(minifb::Error::WindowCreate("test".to_string()))
    );
    assert!(
        modal_snapshot_error(image::ImageError::IoError(io::Error::other("modal failed")))
            .starts_with("failed to write modal snapshot:")
    );
    assert!(
        scenario_snapshot_error(image::ImageError::IoError(io::Error::other(
            "scenario failed"
        )))
        .starts_with("failed to write scenario snapshot:")
    );
}

#[test]
fn command_dispatch_covers_window_modal_summary_and_errors() {
    for values in [
        vec!["bin"],
        vec!["bin", "--unknown"],
        vec!["bin", "--runtime-regression"],
    ] {
        assert!(run_with(&args(&values), ok_window_command, ok_modal_command).is_ok());
    }
    assert!(
        run_with(
            &args(&["bin", "--open-window"]),
            ok_window_command,
            ok_modal_command
        )
        .is_ok()
    );
    assert!(
        run_with(
            &args(&["bin", "--open-modal-window"]),
            ok_window_command,
            ok_modal_command
        )
        .is_ok()
    );
    assert_eq!(
        Err("window failed".to_string()),
        run_with(
            &args(&["bin", "--open-window"]),
            failing_window_command,
            ok_modal_command
        )
    );
    assert!(run(&args(&["bin"])).is_ok());
    assert_eq!(ExitCode::SUCCESS, cli_main());
    assert_eq!(ExitCode::SUCCESS, exit_code(Ok(())));
    assert_eq!(
        ExitCode::from(2),
        exit_code(Err("expected failure".to_string()))
    );
}

#[test]
fn command_dispatch_reports_visual_snapshot_output_errors() -> Result<(), String> {
    let blocking_file = env::temp_dir().join(format!(
        "kuc-storybook-cli-snapshot-blocking-file-{}",
        process::id()
    ));
    fs::create_dir_all(&blocking_file).map_err(io_error_to_string)?;
    let blocking_file_argument = blocking_file.display().to_string();

    let result = run_with(
        &args(&["bin", "--visual-snapshot", &blocking_file_argument]),
        ok_window_command,
        ok_modal_command,
    );
    assert!(matches!(
        result,
        Err(error) if error.starts_with("failed to prepare visual snapshot:")
    ));

    fs::remove_dir_all(blocking_file).map_err(io_error_to_string)?;
    Ok(())
}

#[test]
fn command_dispatch_runs_headless_scenario_and_interaction_audit() {
    for command in ["--headless-scenario", "--headless-interaction-audit"] {
        assert!(
            run_with(
                &args(&["bin", command]),
                ok_window_command,
                ok_modal_command
            )
            .is_ok()
        );
    }
}

#[test]
fn headless_step_runner_stops_at_first_error() {
    let success_count = Cell::new(0);
    let mut steps: [Box<dyn FnMut() -> Result<(), String> + '_>; 3] = [
        Box::new(|| Ok(())),
        Box::new(|| Err("step failed".to_string())),
        Box::new(|| {
            success_count.set(success_count.get() + 1);
            Ok(())
        }),
    ];

    assert_eq!(Err("step failed".to_string()), run_steps(&mut steps));
    assert_eq!(0, success_count.get());
    assert!(steps[2]().is_ok());
    assert_eq!(1, success_count.get());

    let mut success_steps: [Box<dyn FnMut() -> Result<(), String>>; 1] = [Box::new(|| Ok(()))];
    assert!(run_steps(&mut success_steps).is_ok());
}

pub(super) fn ok_window_command(_args: &[String]) -> Result<(), String> {
    Ok(())
}

pub(super) fn failing_window_command(_args: &[String]) -> Result<(), String> {
    Err("window failed".to_string())
}

pub(super) fn ok_modal_command(_args: &[String]) -> Result<(), String> {
    Ok(())
}

pub(super) fn io_error_to_string(error: std::io::Error) -> String {
    error.to_string()
}
