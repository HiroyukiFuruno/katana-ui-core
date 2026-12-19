#!/usr/bin/env python3
from __future__ import annotations
from storybook_native_window_probe_support.c_source import C_SOURCE
from storybook_native_window_probe_support.full_sweep_matrix_checks import (
    FULL_SWEEP_MATRIX_CHECKS,
    INPUT_CONTRACTS,
)
from storybook_native_window_probe_support.full_sweep_result_summary import (
    full_sweep_result_summary,
    probe_page,
)
from storybook_native_window_probe_support.interaction_contracts import (
    EXPECTED_MATRIX_CONTRACTS,
    INTERACTION_CONTRACTS,
    NO_STATE_MATRIX_SCENARIOS,
)
from storybook_native_window_probe_support.matrix_result_summary import (
    full_sweep_contract_failures,
    matrix_result_summary,
    passed_audit_scenarios_by_operation,
    state_label_matches,
    trace_matches_audit_scenario,
    visual_only_audit_scenarios,
)
from storybook_native_window_probe_support.operate_matrix_check import operate_matrix_check
from storybook_native_window_probe_support.operate_required_operation import (
    operate_required_operation,
    state_rows,
)
from storybook_native_window_probe_support.parse_args import (
    cargo_command,
    ensure_binary,
    ensure_helper,
    manifest_entries,
    manifest_pages,
    parse_args,
    parse_bounds,
    require_macos,
    required_operations_for_manifest_entry,
    resolve,
    run,
    window_bounds,
)
from storybook_native_window_probe_support.parse_modal_summary import (
    modal_window_contract_failures,
    operate,
    parse_modal_summary,
)
from storybook_native_window_probe_support.probe_matrix_check_with_retries import (
    probe_full_sweep_check,
    probe_matrix_check_with_retries,
    selected_full_sweep_checks,
    selected_matrix_checks,
)
from storybook_native_window_probe_support.probe_modal_window_check import (
    probe_matrix_check,
    probe_modal_window_check,
)
from storybook_native_window_probe_support.run_probe import run_probe
from storybook_native_window_probe_support.self_test import main, self_test
from storybook_native_window_probe_support.titlebar_fallback import (
    DEFAULT_AUDIT,
    DEFAULT_BINARY,
    DEFAULT_FRAMES,
    DEFAULT_HELPER_DIR,
    DEFAULT_MANIFEST,
    DEFAULT_TRACE_DIR,
    EXPECTED_TRACE_CONTRACTS,
    MAIN_WINDOW_TITLE,
    MATRIX_PRESETS,
    MATRIX_SCENARIOS,
    MODAL_WINDOW_TITLE,
    PROCESS_NAME,
    TITLEBAR_FALLBACK,
)
from storybook_native_window_probe_support.trace_matches import (
    matrix_contract_failures,
    result_summary,
    trace_contract_failures,
    trace_matches,
)
from storybook_native_window_probe_support.window_names import (
    activate_storybook_window,
    click_modal_and_escape,
    click_modal_center,
    input_cmd,
    named_window_bounds,
    read_rows,
    screen_point,
    set_clipboard,
    wait_for_modal_window,
    wait_for_window,
    window_names,
)


if __name__ == "__main__":
    raise SystemExit(main())
