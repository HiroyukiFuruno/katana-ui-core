from __future__ import annotations
import unittest
from .creates_approved_entry_from_current_pending_queue import (
    CreatesApprovedEntryFromCurrentPendingQueueMethods,
)
from .rejects_out_of_order_page import RejectsOutOfOrderPageMethods


class StorybookManualAcceptanceMarkApprovedTest(
    CreatesApprovedEntryFromCurrentPendingQueueMethods,
    RejectsOutOfOrderPageMethods,
    unittest.TestCase,
):
    pass
