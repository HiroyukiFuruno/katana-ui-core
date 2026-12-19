#!/usr/bin/env python3
from __future__ import annotations
from storybook_manual_acceptance_smoke_support.acceptance_contract_failures import (
    acceptance_contract_failures,
    manual_acceptance_evidence_report,
    manual_acceptance_smoke_failures,
    write_evidence_report,
)
from storybook_manual_acceptance_smoke_support.checkbox_pointer_contract_failures import (
    acceptance_audit_failures,
    checkbox_pointer_contract_failures,
    progress_contract_failures,
    scenario_contract_failures,
    string_values,
    text_contract_failures,
)
from storybook_manual_acceptance_smoke_support.command_runner import (
    CommandRunner,
    audit_evidence_for_check,
    audit_operation_for_check,
    audit_scenarios_by_page_and_operation,
    checkbox_pointer_evidence_item_failures,
    evidence_allowed_pages,
    int_value,
    load_evidence_report,
    parse_args,
)
from storybook_manual_acceptance_smoke_support.context import AUDIT_PATH, EVIDENCE_PATH
from storybook_manual_acceptance_smoke_support.evidence_entry_failures import (
    evidence_entry_failures,
    main,
    manual_acceptance_evidence_report_failures,
)
from storybook_manual_acceptance_smoke_support.progress_evidence_item_failures import (
    evidence_item_contract_failures,
    progress_evidence_item_failures,
)


if __name__ == "__main__":
    raise SystemExit(main())
