from guardrails.rust_source import read_module
from pathlib import Path
from .missing_tokens import path_label
from .root import ROOT


def consumer_app_failures(root: Path = ROOT) -> list[str]:
    root_cargo = root / "Cargo.toml"
    justfile = root / "Justfile"
    cargo = root / "examples/kuc-consumer-app/Cargo.toml"
    lib = root / "examples/kuc-consumer-app/src/lib.rs"
    fixtures = root / "examples/kuc-consumer-app/src/fixtures.rs"
    tests = root / "examples/kuc-consumer-app/src/tests.rs"
    main = root / "examples/kuc-consumer-app/src/main.rs"
    src_dir = root / "examples/kuc-consumer-app/src"
    failures: list[str] = []
    for path in (justfile, cargo, lib, fixtures, tests, main):
        if not path.exists():
            failures.append(f"{path_label(path, root)}: consumer app file is missing")
    if failures:
        return failures

    root_source = root_cargo.read_text(encoding="utf-8")
    justfile_source = justfile.read_text(encoding="utf-8")
    cargo_source = cargo.read_text(encoding="utf-8")
    combined = "\n".join(
        read_module(path) for path in sorted(src_dir.glob("*.rs"))
    )
    required_root_tokens = ('"examples/kuc-consumer-app"',)
    required_justfile_tokens = (
        "consumer-app-contract:",
        "test -p kuc-consumer-app --locked",
        "test -p katana-ui-core --test generic_rust_app_contract --locked",
        "test -p katana-ui-core --test generic_rust_app_layout_contract --locked",
        "test -p katana-ui-core --test generic_rust_app_action_contract --locked",
        "integration-test: consumer-app-contract",
        "e2e-test:",
        "bash scripts/storybook-requirement-gate.sh",
        "smoke-test: storybook-smoke storybook-interaction-smoke",
        "release-readiness-check: integration-test e2e-test smoke-test",
    )
    if not ("kuc-guardrails: consumer-app-contract" in justfile_source or ("full) just kuc-guardrails-full" in justfile_source and "kuc-guardrails-full: consumer-app-contract" in justfile_source)):
        failures.append("Justfile: consumer app contract must be included in full guardrails")
    required_cargo_tokens = ("katana-ui-core.workspace = true",)
    required_source_tokens = (
        "ComponentTree::new",
        "Panel::new",
        "SplitPane::new",
        "ScrollArea::new",
        "CloseableTabStrip::new",
        "Input::new",
        "TextArea::new",
        "SelectionList::new",
        "Toolbar::new",
        "apply_action",
        "UiAction::invoke_callback",
        "invoke_search_callback",
        "add_fixed_tab",
        "CloseableTabStripAction::AddTab",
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
        "consumer_app_handles_input_textarea_scroll_split_and_tabs",
        "consumer_app_handles_workspace_tab_bulk_actions",
        "consumer_app_keeps_endpoint_closes_noop_and_non_closeable_tabs",
        "consumer_app_handles_workspace_tab_context_commands",
        "consumer_app_observes_tab_pin_and_group_events",
    )
    failures.extend(
        f"Cargo.toml: consumer app workspace member missing `{token}`"
        for token in required_root_tokens
        if token not in root_source
    )
    failures.extend(
        f"Justfile: consumer app contract recipe missing `{token}`"
        for token in required_justfile_tokens
        if token not in justfile_source
    )
    failures.extend(
        f"{path_label(cargo, root)}: consumer app dependency missing `{token}`"
        for token in required_cargo_tokens
        if token not in cargo_source
    )
    for forbidden in ("katana-ui-core-storybook",):
        if forbidden in cargo_source:
            failures.append(
                f"{path_label(cargo, root)}: consumer app must depend only on katana-ui-core, not `{forbidden}`"
            )
    failures.extend(
        f"examples/kuc-consumer-app: consumer app contract missing `{token}`"
        for token in required_source_tokens
        if token not in combined
    )
    return failures


def adapter_consumer_app_failures(root: Path = ROOT) -> list[str]:
    return []


def storybook_requirement_gate_command_failures(root: Path = ROOT) -> list[str]:
    failures: list[str] = []
    required_commands = (
        (
            root / "scripts/storybook-requirement-gate.sh",
            "cargo rustc --release -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- -D warnings",
        ),
        (
            root / "scripts/storybook-headless-smoke.sh",
            "cargo rustc -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- -D warnings",
        ),
        (
            root / "scripts/assert-menu-button-contract.sh",
            '"${CARGO_CMD[@]}" rustc -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- -D warnings',
        ),
    )
    forbidden = (
        'RUSTFLAGS="-D warnings" cargo build',
        "RUSTFLAGS='-D warnings' cargo build",
        'RUSTFLAGS="-D warnings" "${CARGO_CMD[@]}" build',
        "RUSTFLAGS='-D warnings' \"${CARGO_CMD[@]}\" build",
    )
    for gate, command in required_commands:
        if not gate.exists():
            failures.append(f"{path_label(gate, root)}: Storybook gate script is missing")
            continue
        source = gate.read_text(encoding="utf-8")
        if command not in source:
            failures.append(
                f"{path_label(gate, root)}: Storybook gate must deny warnings on the Storybook target with `{command}`"
            )
        failures.extend(
            f"{path_label(gate, root)}: Storybook gate must not apply KUC warning policy to path dependencies with `{token}`"
            for token in forbidden
            if token in source
        )
    return failures
