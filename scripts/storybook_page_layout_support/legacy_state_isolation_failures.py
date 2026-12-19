from guardrails.rust_source import read_module
from pathlib import Path
from .context import LEGACY_STATE_ISOLATION_ENTRY, LEGACY_STATE_ISOLATION_MODULE


def legacy_state_isolation_failures(root: Path) -> list[str]:
    """Verify the wired regression, rather than a historical test-function name."""
    entry_path = root / LEGACY_STATE_ISOLATION_ENTRY
    module_path = root / LEGACY_STATE_ISOLATION_MODULE
    if not entry_path.exists():
        return [f"missing state-isolation entrypoint: {LEGACY_STATE_ISOLATION_ENTRY}"]
    if not module_path.exists():
        return [f"missing state-isolation module: {LEGACY_STATE_ISOLATION_MODULE}"]
    entry = read_module(entry_path)
    module = read_module(module_path)
    failures: list[str] = []
    if (
        '#[path = "legacy_01_24_state_isolation_tests.rs"]' not in entry
        or "mod legacy_01_24_state_isolation_tests;" not in entry
    ):
        failures.append("legacy page/preset isolation regression is not wired from its test entrypoint")
    required_assertion_tokens = (
        "#[test]",
        "legacy_01_24_contracts()",
        "state.select_page(case.page)",
        "click_preview(&mut state, case.page)",
        "click_settings(&mut state, case.page)",
        "state.select_page(other_page(case.page))",
        '"idle"',
        '"none"',
        "0, state.screen_state.settings_revision",
        "state.select_page(case.page)",
        "state.select_preset(other_preset_index)",
        "expected_preset_default_state_label",
        "state.select_preset(stored_preset_index)",
        "assert_eq!(\n        *stored,",
        '"{} page restore"',
        '"{} preset restore"',
    )
    failures.extend(
        f"legacy page/preset isolation regression missing assertion evidence: {token}"
        for token in required_assertion_tokens
        if token not in module
    )
    return failures
