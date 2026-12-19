mod headless_command;

mod snapshot_command;

mod snapshot_output;

#[cfg(test)]
use headless_command::{modal_snapshot_error, run_steps, scenario_snapshot_error, write_json};

use headless_command::{run_headless_interaction_audit, run_headless_scenario};

use katana_ui_core_storybook::{
    DEFAULT_STORYBOOK_PAGE, StorybookRoutes, StorybookSummary, StorybookVisual,
    StorybookVisualError,
};

use snapshot_command::SnapshotCommand;

use std::env;

use std::path::Path;

use std::process::ExitCode;

const DEFAULT_WINDOW_FRAMES: usize = 0;

const WINDOW_FIRST_ARG_INDEX: usize = 2;

const PRESET_ARG: &str = "--preset";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct OpenWindowRequest {
    frames: usize,
    page: Option<&'static str>,
    preset_index: Option<usize>,
}

fn open_window_request(args: &[String]) -> Result<OpenWindowRequest, String> {
    let mut preset_index = None;
    let mut position = WINDOW_FIRST_ARG_INDEX;
    let Some(first_arg) = args.get(WINDOW_FIRST_ARG_INDEX) else {
        return Ok(OpenWindowRequest {
            frames: DEFAULT_WINDOW_FRAMES,
            page: None,
            preset_index: None,
        });
    };
    let (frames, mut page) = match first_arg.parse::<usize>() {
        Ok(frames) => {
            position += 1;
            (frames, None)
        }
        Err(_) if first_arg == PRESET_ARG => (DEFAULT_WINDOW_FRAMES, None),
        Err(_) => {
            position += 1;
            (
                DEFAULT_WINDOW_FRAMES,
                Some(resolve_storybook_page(first_arg).ok_or(unknown_storybook_page(first_arg))?),
            )
        }
    };
    while let Some(arg) = args.get(position) {
        if arg == PRESET_ARG {
            let Some(value) = args.get(position + 1) else {
                return Err("missing value for --preset".to_string());
            };
            preset_index = Some(
                value
                    .parse::<usize>()
                    .map_err(|_| format!("invalid --preset value: {value}"))?,
            );
            position += 2;
            continue;
        }
        if page.is_none() {
            page = Some(resolve_storybook_page(arg).ok_or(unknown_storybook_page(arg))?);
            position += 1;
            continue;
        }
        return Err(format!("unexpected --open-window argument: {arg}"));
    }
    Ok(OpenWindowRequest {
        frames,
        page,
        preset_index,
    })
}

#[cfg(test)]
fn minifb_error(error: minifb::Error) -> String {
    error.to_string()
}

fn resolve_storybook_page(value: &str) -> Option<&'static str> {
    StorybookRoutes
        .default_routes()
        .into_iter()
        .find(|route| route.page == value)
        .map(|route| route.page)
}

fn print_runtime_regression() {
    println!(
        "katana-ui-core-storybook-runtime: {}",
        StorybookVisual.runtime_report().summary()
    );
}

#[cfg(test)]
#[path = "main/tests.rs"]
mod tests;

#[path = "main/open_window_storybook.rs"]
mod open_window_storybook;
use open_window_storybook::{main, unknown_storybook_page};
