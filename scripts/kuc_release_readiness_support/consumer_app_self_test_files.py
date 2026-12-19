from pathlib import Path


def write_consumer_app_self_test_files(
    root: Path,
    include_member: bool,
    include_dynamic_actions: bool = True,
) -> None:
    root.mkdir(parents=True, exist_ok=True)
    members = '"examples/kuc-consumer-app"' if include_member else '"crates/katana-ui-core"'
    (root / "Cargo.toml").write_text(f"[workspace]\nmembers = [{members}]\n", encoding="utf-8")
    (root / "Justfile").write_text(
        "consumer-app-contract:\n"
        "    cargo test -p kuc-consumer-app --locked\n"
        "    cargo test -p katana-ui-core --test generic_rust_app_contract --locked\n"
        "    cargo test -p katana-ui-core --test generic_rust_app_layout_contract --locked\n"
        "    cargo test -p katana-ui-core --test generic_rust_app_action_contract --locked\n"
        "integration-test: consumer-app-contract\n"
        "e2e-test:\n"
        "    bash scripts/storybook-requirement-gate.sh\n"
        "smoke-test: storybook-smoke storybook-interaction-smoke\n"
        "kuc-guardrails: consumer-app-contract\n"
        "release-readiness-check: integration-test e2e-test smoke-test\n",
        encoding="utf-8",
    )
    app = root / "examples/kuc-consumer-app"
    (app / "src").mkdir(parents=True)
    (app / "Cargo.toml").write_text(
        "[package]\nname = \"kuc-consumer-app\"\n"
        "[dependencies]\nkatana-ui-core.workspace = true\n",
        encoding="utf-8",
    )
    source_tokens = [
        "ComponentTree::new Panel::new SplitPane::new ScrollArea::new",
        "CloseableTabStrip::new Input::new TextArea::new SelectionList::new",
        "Toolbar::new apply_action CloseableTabStripAction::AddTab",
        "add_fixed_tab consumer_app_keeps_endpoint_closes_noop_and_non_closeable_tabs",
        "consumer_app_handles_input_textarea_scroll_split_and_tabs",
    ]
    if include_dynamic_actions:
        source_tokens.extend(
            (
                "UiAction::invoke_callback invoke_search_callback",
                "CloseableTabStripAction::CloseOthers",
                "CloseableTabStripAction::CloseToRight",
                "CloseableTabStripAction::CloseToLeft",
                "CloseableTabStripAction::CloseAll",
                "CloseableTabStripAction::PinTab",
                "CloseableTabStripAction::MoveToGroup",
                "CloseableTabStripEvent::TabPinChanged",
                "CloseableTabStripEvent::TabGroupChanged",
                "CloseableTabStripEvent::GroupCreated",
                "CloseableTabContextCommand::CloseOthers",
                "consumer_app_handles_workspace_tab_bulk_actions",
                "consumer_app_handles_workspace_tab_context_commands",
                "consumer_app_observes_tab_pin_and_group_events",
            )
        )
    source = " ".join(source_tokens)
    (app / "src/lib.rs").write_text(source, encoding="utf-8")
    (app / "src/fixtures.rs").write_text(source, encoding="utf-8")
    (app / "src/tests.rs").write_text(source, encoding="utf-8")
    (app / "src/main.rs").write_text(source, encoding="utf-8")


def write_storybook_requirement_gate_self_test_files(
    root: Path,
    use_target_rustc: bool,
) -> None:
    scripts = root / "scripts"
    scripts.mkdir(parents=True, exist_ok=True)
    requirement_command = (
        "cargo rustc --release -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- -D warnings"
        if use_target_rustc
        else 'RUSTFLAGS="-D warnings" cargo build --release -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked'
    )
    smoke_command = (
        "cargo rustc -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- -D warnings"
        if use_target_rustc
        else 'RUSTFLAGS="-D warnings" cargo build -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked'
    )
    menu_command = (
        '"${CARGO_CMD[@]}" rustc -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- -D warnings'
        if use_target_rustc
        else 'RUSTFLAGS="-D warnings" "${CARGO_CMD[@]}" build -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked'
    )
    (scripts / "storybook-requirement-gate.sh").write_text(
        "#!/usr/bin/env bash\nset -euo pipefail\n" f"{requirement_command}\n",
        encoding="utf-8",
    )
    (scripts / "storybook-headless-smoke.sh").write_text(
        "#!/usr/bin/env bash\nset -euo pipefail\n" f"{smoke_command}\n",
        encoding="utf-8",
    )
    (scripts / "assert-menu-button-contract.sh").write_text(
        "#!/usr/bin/env bash\nset -euo pipefail\nread -r -a CARGO_CMD <<<\"${CARGO:-cargo}\"\n"
        f"{menu_command}\n",
        encoding="utf-8",
    )


def write_justfile_fmt_scope_self_test_file(root: Path, use_scoped_packages: bool) -> None:
    root.mkdir(parents=True, exist_ok=True)
    scoped_packages = (
        'KUC_FORMAT_PACKAGES := "-p katana-ui-core -p katana-ui-core-storybook -p kuc-consumer-app"\n'
        "\n"
        "fmt:\n"
        "    {{CARGO}} fmt {{KUC_FORMAT_PACKAGES}}\n"
        "\n"
        "fmt-check:\n"
        "    {{CARGO}} fmt {{KUC_FORMAT_PACKAGES}} -- --check\n"
    )
    dependency_wide = (
        "fmt:\n"
        "    {{CARGO}} fmt --all\n"
        "\n"
        "fmt-check:\n"
        "    {{CARGO}} fmt --all -- --check\n"
    )
    source = scoped_packages if use_scoped_packages else dependency_wide
    (root / "Justfile").write_text(source, encoding="utf-8")


def write_justfile_lint_scope_self_test_file(root: Path, use_scoped_packages: bool) -> None:
    root.mkdir(parents=True, exist_ok=True)
    lint_flags = (
        "-D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::todo "
        "-D clippy::unimplemented -D clippy::dbg_macro -D clippy::panic -D clippy::wildcard_imports"
    )
    scoped_packages = (
        'KUC_WORKSPACE_PACKAGES := "-p katana-ui-core -p katana-ui-core-storybook -p kuc-consumer-app"\n'
        "\n"
        "lint:\n"
        f"    {{{{CARGO}}}} clippy -j {{{{JOBS}}}} -p katana-ui-core --lib --all-features --locked -- {lint_flags}\n"
        f"    {{{{CARGO}}}} clippy -j {{{{JOBS}}}} -p katana-ui-core --tests --no-default-features --locked -- {lint_flags}\n"
        "    {{CARGO}} clippy -j {{JOBS}} -p katana-ui-core --all-targets --all-features --locked -- -D warnings\n"
        f"    {{{{CARGO}}}} clippy -j {{{{JOBS}}}} -p katana-ui-core-storybook -p kuc-consumer-app --all-targets --all-features --locked -- {lint_flags}\n"
    )
    dependency_wide = (
        "lint:\n"
        f"    RUSTFLAGS=\"-D warnings\" {{{{CARGO}}}} clippy -j {{{{JOBS}}}} --workspace --all-targets --all-features --locked -- {lint_flags}\n"
    )
    source = scoped_packages if use_scoped_packages else dependency_wide
    (root / "Justfile").write_text(source, encoding="utf-8")
