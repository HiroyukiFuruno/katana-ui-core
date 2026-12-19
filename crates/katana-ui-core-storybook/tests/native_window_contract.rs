#[cfg(target_os = "linux")]
use std::ffi::OsString;

#[cfg(target_os = "linux")]
use std::path::{Path, PathBuf};

#[cfg(target_os = "linux")]
use std::process::{Child, Command};

#[cfg(target_os = "linux")]
const MAX_PARALLEL_CASES: usize = 2;

#[cfg(target_os = "linux")]
struct ContractCase {
    label: &'static str,
    args: Vec<OsString>,
    expected_code: i32,
    artifact_dir: Option<PathBuf>,
}

#[cfg(target_os = "linux")]
struct RunningCase {
    case: ContractCase,
    child: Child,
}

#[cfg(target_os = "linux")]
fn window_cases() -> Vec<ContractCase> {
    ["button", "text-area", "command-chrome", "text-command-root"]
        .into_iter()
        .map(|page| ContractCase::new(page, 0, &["--open-window", "1", page]))
        .collect()
}

#[cfg(target_os = "linux")]
fn blocking_cases(output_root: &Path) -> Result<Vec<ContractCase>, Box<dyn std::error::Error>> {
    [
        ("blocked text artifact", "--text-surface-artifact"),
        ("blocked chrome artifact", "--command-chrome-artifact"),
        ("blocked root artifact", "--text-command-root-artifact"),
        ("blocked visual snapshot", "--visual-snapshot"),
    ]
    .into_iter()
    .enumerate()
    .map(|(index, (label, flag))| {
        let blocking_file =
            output_root.join(format!("blocking-file-{}-{index}", std::process::id()));
        std::fs::write(&blocking_file, b"not a directory")?;
        let mut permissions = std::fs::metadata(&blocking_file)?.permissions();
        permissions.set_readonly(true);
        std::fs::set_permissions(&blocking_file, permissions)?;
        Ok(ContractCase::with_path(
            label,
            2,
            flag,
            &blocking_file,
            None,
        ))
    })
    .collect()
}

#[cfg(target_os = "linux")]
fn artifact_cases(output_root: &Path) -> Vec<ContractCase> {
    [
        ("text artifact", "--text-surface-artifact", "text-surface"),
        (
            "chrome artifact",
            "--command-chrome-artifact",
            "command-chrome",
        ),
        (
            "root artifact",
            "--text-command-root-artifact",
            "text-command-root",
        ),
    ]
    .into_iter()
    .map(|(label, flag, directory)| {
        let output = output_root.join(directory);
        ContractCase::with_path(label, 0, flag, &output, Some(output.clone()))
    })
    .collect()
}

#[cfg(target_os = "linux")]
#[path = "native_window_contract/cases.rs"]
mod cases;
#[cfg(target_os = "linux")]
use cases::{basic_cases, run_cases};

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires a Linux Xvfb display"]
fn native_xvfb_integration_covers_storybook_dependency_adapters()
-> Result<(), Box<dyn std::error::Error>> {
    let output_root =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join("native-window-contract-artifacts");
    std::fs::create_dir_all(&output_root)?;

    let mut cases = basic_cases();
    cases.extend(window_cases());
    cases.extend(blocking_cases(&output_root)?);
    cases.extend(artifact_cases(&output_root));
    run_cases(
        env!("CARGO_BIN_EXE_katana-ui-core-storybook"),
        &output_root,
        cases,
    )
}
