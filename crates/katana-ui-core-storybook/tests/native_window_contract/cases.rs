use super::{Command, ContractCase, MAX_PARALLEL_CASES, OsString, Path, PathBuf, RunningCase};

impl ContractCase {
    pub(super) fn new(label: &'static str, expected_code: i32, args: &[&str]) -> Self {
        Self {
            label,
            args: args.iter().map(OsString::from).collect(),
            expected_code,
            artifact_dir: None,
        }
    }

    pub(super) fn with_path(
        label: &'static str,
        expected_code: i32,
        flag: &str,
        path: &Path,
        artifact_dir: Option<PathBuf>,
    ) -> Self {
        Self {
            label,
            args: vec![OsString::from(flag), path.as_os_str().to_owned()],
            expected_code,
            artifact_dir,
        }
    }
}

fn wait_batch(mut batch: Vec<RunningCase>) -> Result<(), Box<dyn std::error::Error>> {
    let mut failures = Vec::new();
    for mut running in batch.drain(..) {
        match running.child.wait() {
            Ok(status) if status.code() == Some(running.case.expected_code) => {
                if running
                    .case
                    .artifact_dir
                    .as_ref()
                    .is_some_and(|path| !path.is_dir())
                {
                    failures.push(format!(
                        "{} did not create its artifact directory",
                        running.case.label
                    ));
                }
            }
            Ok(status) => failures.push(format!(
                "{} exited with {:?}, expected {}",
                running.case.label,
                status.code(),
                running.case.expected_code
            )),
            Err(error) => failures.push(format!("{} wait failed: {error}", running.case.label)),
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("; ").into())
    }
}

pub(super) fn run_cases(
    executable: &str,
    trace_root: &Path,
    cases: Vec<ContractCase>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut batch = Vec::with_capacity(MAX_PARALLEL_CASES);
    for (index, case) in cases.into_iter().enumerate() {
        let trace = trace_root.join(format!(
            "native-window-contract-{}-{index}.jsonl",
            std::process::id()
        ));
        let child = match Command::new(executable)
            .args(&case.args)
            .env("KUC_STORYBOOK_MOUSE_TRACE", trace)
            .spawn()
        {
            Ok(child) => child,
            Err(error) => {
                let cleanup = wait_batch(std::mem::take(&mut batch));
                return Err(format!(
                    "{} spawn failed: {error}; prior batch cleanup: {cleanup:?}",
                    case.label
                )
                .into());
            }
        };
        batch.push(RunningCase { case, child });
        if batch.len() == MAX_PARALLEL_CASES {
            wait_batch(std::mem::take(&mut batch))?;
        }
    }
    wait_batch(batch)
}

pub(super) fn basic_cases() -> Vec<ContractCase> {
    vec![
        ContractCase::new("default", 0, &[]),
        ContractCase::new("unknown option", 0, &["--unknown"]),
        ContractCase::new("runtime regression", 0, &["--runtime-regression"]),
        ContractCase::new("headless scenario", 0, &["--headless-scenario"]),
        ContractCase::new(
            "headless interaction audit",
            0,
            &["--headless-interaction-audit"],
        ),
        ContractCase::new(
            "preset window",
            0,
            &["--open-window", "1", "button", "--preset", "1"],
        ),
        ContractCase::new("modal window", 0, &["--open-modal-window", "1"]),
        ContractCase::new(
            "missing text artifact output",
            2,
            &["--text-surface-artifact"],
        ),
        ContractCase::new(
            "missing chrome artifact output",
            2,
            &["--command-chrome-artifact"],
        ),
        ContractCase::new(
            "missing root artifact output",
            2,
            &["--text-command-root-artifact"],
        ),
    ]
}
