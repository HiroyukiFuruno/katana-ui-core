use super::{
    DEFAULT_STORYBOOK_PAGE, DEFAULT_WINDOW_FRAMES, ExitCode, Path, SnapshotCommand,
    StorybookSummary, StorybookVisual, StorybookVisualError, env, open_window_request,
    print_runtime_regression, run_headless_interaction_audit, run_headless_scenario,
};

pub(super) fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    exit_code(run(&args))
}

pub(super) fn exit_code(result: Result<(), String>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

pub(super) fn run(args: &[String]) -> Result<(), String> {
    run_with(args, open_window, open_modal_window)
}

pub(super) fn run_with(
    args: &[String],
    open_window_command: impl FnOnce(&[String]) -> Result<(), String>,
    open_modal_command: impl FnOnce(&[String]) -> Result<(), String>,
) -> Result<(), String> {
    if let Some(command) = args.get(1).map(String::as_str) {
        return match command {
            "--text-surface-artifact" => write_text_surface_artifact(args),
            "--command-chrome-artifact" => write_command_chrome_artifact(args),
            "--text-command-root-artifact" => write_text_command_root_artifact(args),
            "--visual-snapshot" => SnapshotCommand::save_snapshot(args),
            "--open-window" => open_window_command(args),
            "--open-modal-window" => open_modal_command(args),
            "--runtime-regression" => {
                print_runtime_regression();
                Ok(())
            }
            "--headless-scenario" => run_headless_scenario(),
            "--headless-interaction-audit" => run_headless_interaction_audit(),
            _ => {
                print_summary();
                Ok(())
            }
        };
    }
    print_summary();
    Ok(())
}

pub(super) fn write_text_surface_artifact(args: &[String]) -> Result<(), String> {
    let Some(output_dir) = args.get(2) else {
        return Err("missing output directory for --text-surface-artifact".to_owned());
    };
    if let Err(error) = StorybookVisual::write_text_surface_artifact(Path::new(output_dir)) {
        return Err(format!(
            "failed to write TextSurface Storybook artifact: {error}"
        ));
    }
    println!("katana-ui-core-storybook-text-surface-artifact: {output_dir}");
    Ok(())
}

pub(super) fn write_command_chrome_artifact(args: &[String]) -> Result<(), String> {
    let Some(output_dir) = args.get(2) else {
        return Err("missing output directory for --command-chrome-artifact".to_owned());
    };
    if let Err(error) = StorybookVisual::write_command_chrome_artifact(Path::new(output_dir)) {
        return Err(format!(
            "failed to write CommandChrome Storybook artifact: {error}"
        ));
    }
    println!("katana-ui-core-storybook-command-chrome-artifact: {output_dir}");
    Ok(())
}

pub(super) fn write_text_command_root_artifact(args: &[String]) -> Result<(), String> {
    let Some(output_dir) = args.get(2) else {
        return Err("missing output directory for --text-command-root-artifact".to_owned());
    };
    if let Err(error) = StorybookVisual::write_text_command_root_artifact(Path::new(output_dir)) {
        return Err(format!(
            "failed to write TextCommandRoot Storybook artifact: {error}"
        ));
    }
    println!("katana-ui-core-storybook-text-command-root-artifact: {output_dir}");
    Ok(())
}

pub(super) fn print_summary() {
    println!("katana-ui-core-storybook: {}", StorybookSummary.render());
}

pub(super) fn open_window(args: &[String]) -> Result<(), String> {
    open_window_with(args, open_storybook_window)
}

pub(super) fn open_storybook_window(
    frames: usize,
    page: &'static str,
    preset_index: Option<usize>,
) -> Result<(), String> {
    StorybookVisual
        .open_window_for_page_and_preset(frames, page, preset_index)
        .map_err(storybook_visual_error)
}

pub(super) fn open_window_with(
    args: &[String],
    opener: impl FnOnce(usize, &'static str, Option<usize>) -> Result<(), String>,
) -> Result<(), String> {
    let request = open_window_request(args)?;
    let page = request.page.unwrap_or(DEFAULT_STORYBOOK_PAGE);
    opener(request.frames, page, request.preset_index)
        .map_err(|error| format!("failed to open storybook window: {error}"))?;
    println!(
        "katana-ui-core-storybook-window: frames={} page={}",
        request.frames, page
    );
    Ok(())
}

pub(super) fn unknown_storybook_page(value: &str) -> String {
    format!("unknown Storybook page for --open-window: {value}")
}

pub(super) fn storybook_visual_error(error: StorybookVisualError) -> String {
    error.to_string()
}

pub(super) fn open_modal_window(args: &[String]) -> Result<(), String> {
    open_modal_window_with(args, open_storybook_modal_window)
}

pub(super) fn open_storybook_modal_window(
    frames: usize,
) -> Result<katana_ui_core_storybook::StorybookWindowRun, String> {
    StorybookVisual
        .open_modal_window(frames)
        .map_err(storybook_visual_error)
}

pub(super) fn open_modal_window_with(
    args: &[String],
    opener: impl FnOnce(usize) -> Result<katana_ui_core_storybook::StorybookWindowRun, String>,
) -> Result<(), String> {
    let frames = args
        .get(2)
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(DEFAULT_WINDOW_FRAMES);
    let report = opener(frames)
        .map_err(|error| format!("failed to open storybook modal window: {error}"))?;
    println!(
        "katana-ui-core-storybook-modal-window: {}",
        report.summary()
    );
    Ok(())
}
