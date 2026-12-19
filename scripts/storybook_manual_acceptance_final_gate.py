#!/usr/bin/env python3
from __future__ import annotations
from storybook_manual_acceptance_smoke import EVIDENCE_PATH
from storybook_manual_acceptance_approve import APPROVAL_LOG_PATH
from storybook_manual_acceptance_final_gate_support.final_approval_evidence_failures import (
    final_approval_evidence_failures,
    ledger_pending_failures,
    ledger_required_page_for_ui,
    priority_order_pending_failures,
    split_markdown_row,
)
from storybook_manual_acceptance_final_gate_support.final_approval_matches_evidence_failures import (
    final_approval_matches_evidence_failures,
)
from storybook_manual_acceptance_final_gate_support.ledger_path import (
    LEDGER_PATH,
    PRIORITY_ORDER_PATH,
    REQUIRED_MANUAL_ACCEPTANCE_CHECKS,
    REQUIRED_MANUAL_ACCEPTANCE_DEPENDENCIES,
    REQUIRED_MANUAL_ACCEPTANCE_FRAMES,
    REQUIRED_MANUAL_ACCEPTANCE_LAYERS,
    REQUIRED_MANUAL_ACCEPTANCE_OPERATIONS,
    REQUIRED_MANUAL_ACCEPTANCE_ORDER,
    REQUIRED_MANUAL_ACCEPTANCE_PAGES,
)
from storybook_manual_acceptance_final_gate_support.ledger_verified_failures import (
    ledger_verified_failures,
    main,
    manifest_shape_failures,
    manual_acceptance_final_gate_failures,
)
from storybook_manual_acceptance_final_gate_support.manual_acceptance_target_sync_failures import (
    acceptance_checks_by_page,
    acceptance_observations_by_page,
    checkbox_pointer_final_evidence_failures,
    int_value,
    manifest_string_list_by_page,
    manual_acceptance_target_sync_failures,
)
from storybook_manual_acceptance_final_gate_support.parse_args import (
    evidence_contract_by_page,
    is_manual_acceptance_target,
    load_json_array,
    minimum_observation_frames_by_page,
    parse_args,
    required_page_order_failures,
    string_field_by_page,
    string_values,
    unique_entries_by_required_page,
)
from storybook_manual_acceptance_final_gate_support.progress_final_evidence_failures import (
    final_evidence_item_contract_failures,
    progress_final_evidence_failures,
)
from storybook_manual_acceptance_final_gate_support.required_manual_acceptance_evidence_contract import (
    REQUIRED_MANUAL_ACCEPTANCE_EVIDENCE_CONTRACT,
    REQUIRED_MANUAL_ACCEPTANCE_OBSERVATIONS,
)


if __name__ == "__main__":
    raise SystemExit(main())
