#!/usr/bin/env python3
from __future__ import annotations
from storybook_manual_acceptance_approve_support.approve_manual_acceptance import (
    approve_manual_acceptance,
    main,
)
from storybook_manual_acceptance_approve_support.context import (
    APPROVAL_LOG_PATH,
    LEDGER_PATH,
    PENDING_MARKER,
    VERIFIED_STATUS,
)
from storybook_manual_acceptance_approve_support.manifest_change import (
    ManifestChange,
    approve_ledger_pages,
    approve_manifest_pages,
    join_markdown_row,
    ledger_page_for_ui,
    mark_user_confirmation_done,
    split_markdown_row,
)
from storybook_manual_acceptance_approve_support.parse_args import (
    approval_allowed_pages,
    enforce_next_pending_page,
    enforce_single_pending_page,
    manual_acceptance_approval_failures,
    parse_args,
)


if __name__ == "__main__":
    raise SystemExit(main())
