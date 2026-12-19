#!/usr/bin/env python3
from __future__ import annotations
from storybook_manual_acceptance_queue_support.context import MANIFEST_PATH, MANUAL_GATE, OPEN_WINDOW_PREFIX
from storybook_manual_acceptance_queue_support.manual_acceptance_queue import (
    main,
    manual_acceptance_queue,
    require_no_pending_dependencies,
)
from storybook_manual_acceptance_queue_support.parse_args import (
    format_queue_entry,
    manual_acceptance_order,
    minimum_observation_frames,
    optional_evidence_contract,
    parse_args,
    require_pending_audit_status,
    required_string,
    required_string_list,
    required_unique_string_list,
    smoke_command,
    string_values,
)


if __name__ == "__main__":
    raise SystemExit(main())
