from __future__ import annotations
import unittest
from .approves_only_next_pending_page_in_manifest_and_ledger import (
    ApprovesOnlyNextPendingPageInManifestAndLedgerMethods,
)
from .rejects_approval_log_entry_without_approval_metadata import (
    RejectsApprovalLogEntryWithoutApprovalMetadataMethods,
)
from .rejects_future_pending_approval_before_manifest_update import (
    RejectsFuturePendingApprovalBeforeManifestUpdateMethods,
)
from .rejects_multiple_pages_at_once import RejectsMultiplePagesAtOnceMethods


class StorybookManualAcceptanceApproveTest(
    ApprovesOnlyNextPendingPageInManifestAndLedgerMethods,
    RejectsApprovalLogEntryWithoutApprovalMetadataMethods,
    RejectsFuturePendingApprovalBeforeManifestUpdateMethods,
    RejectsMultiplePagesAtOnceMethods,
    unittest.TestCase,
):
    pass
