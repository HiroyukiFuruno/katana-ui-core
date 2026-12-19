from pathlib import Path
from .missing_tokens import path_label
from .root import ROOT


def justfile_fmt_scope_failures(root: Path = ROOT) -> list[str]:
    justfile = root / "Justfile"
    if not justfile.exists():
        return [f"{path_label(justfile, root)}: Justfile is missing"]
    source = justfile.read_text(encoding="utf-8")
    required = (
        'KUC_FORMAT_PACKAGES := "-p katana-ui-core -p katana-ui-core-storybook -p kuc-consumer-app"',
        "{{CARGO}} fmt {{KUC_FORMAT_PACKAGES}}",
        "{{CARGO}} fmt {{KUC_FORMAT_PACKAGES}} -- --check",
    )
    forbidden = (
        "{{CARGO}} fmt --all",
        "{{CARGO}} fmt --workspace",
        "cargo fmt --all",
        "cargo fmt --workspace",
    )
    failures = [
        f"{path_label(justfile, root)}: fmt gate must scope formatting to KUC workspace packages with `{token}`"
        for token in required
        if token not in source
    ]
    failures.extend(
        f"{path_label(justfile, root)}: fmt gate must not format path dependencies with `{token}`"
        for token in forbidden
        if token in source
    )
    return failures


def justfile_lint_scope_failures(root: Path = ROOT) -> list[str]:
    justfile = root / "Justfile"
    if not justfile.exists():
        return [f"{path_label(justfile, root)}: Justfile is missing"]
    source = justfile.read_text(encoding="utf-8")
    required = (
        'KUC_WORKSPACE_PACKAGES := "-p katana-ui-core -p katana-ui-core-storybook -p kuc-consumer-app"',
        "{{CARGO}} clippy -j {{JOBS}} -p katana-ui-core --lib --all-features --locked -- -D warnings",
        "{{CARGO}} clippy -j {{JOBS}} -p katana-ui-core --tests --no-default-features --locked -- -D warnings",
        "{{CARGO}} clippy -j {{JOBS}} -p katana-ui-core --all-targets --all-features --locked -- -D warnings",
        "{{CARGO}} clippy -j {{JOBS}} -p katana-ui-core-storybook -p kuc-consumer-app --all-targets --all-features --locked -- -D warnings",
    )
    forbidden = (
        'RUSTFLAGS="-D warnings" {{CARGO}} clippy',
        "RUSTFLAGS='-D warnings' {{CARGO}} clippy",
        "{{CARGO}} clippy -j {{JOBS}} --workspace",
        "cargo clippy --workspace",
    )
    failures = [
        f"{path_label(justfile, root)}: lint gate must scope Clippy to KUC workspace packages with `{token}`"
        for token in required
        if token not in source
    ]
    failures.extend(
        f"{path_label(justfile, root)}: lint gate must not deny warnings for path dependencies with `{token}`"
        for token in forbidden
        if token in source
    )
    return failures
