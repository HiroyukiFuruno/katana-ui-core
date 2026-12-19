#!/usr/bin/env python3
from __future__ import annotations
from storybook_manifest_interaction_smoke_support.context import AUDIT_PATH, MANIFEST_PATH
from storybook_manifest_interaction_smoke_support.operation_kinds import (
    defaults_for,
    entry_failures,
    has_manual_acceptance_pending,
    operation_kinds,
    string_values,
)
from storybook_manifest_interaction_smoke_support.parse_args import (
    acceptance_check_name,
    has_progress_bar_indeterminate_motion_contract,
    has_progress_bar_pointer_contract,
    has_progress_bar_timed_cycle_contract,
    has_progress_bar_timed_tick_contract,
    has_text_entry_paste_contract,
    has_text_keyboard_copy_contract,
    has_text_keyboard_paste_ignored_contract,
    has_text_zero_distance_drag_contract,
    parse_args,
)
from storybook_manifest_interaction_smoke_support.scenario_pages import (
    load_json,
    main,
    manifest_smoke_failures,
    scenario_pages,
)


if __name__ == "__main__":
    raise SystemExit(main())
