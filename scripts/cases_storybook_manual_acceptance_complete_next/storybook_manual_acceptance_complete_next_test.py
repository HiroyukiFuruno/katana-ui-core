from __future__ import annotations
import unittest
from .completes_only_next_pending_page_after_user_ok import CompletesOnlyNextPendingPageAfterUserOkMethods
from .rejects_without_ledger_pending_before_writing_approval_log import (
    RejectsWithoutLedgerPendingBeforeWritingApprovalLogMethods,
)


class StorybookManualAcceptanceCompleteNextTest(
    CompletesOnlyNextPendingPageAfterUserOkMethods,
    RejectsWithoutLedgerPendingBeforeWritingApprovalLogMethods,
    unittest.TestCase,
):
    pass
