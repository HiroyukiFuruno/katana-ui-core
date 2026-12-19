from __future__ import annotations
import unittest
from .full_guard_receipt_hook_sources_require_full_validation import (
    FullGuardReceiptHookSourcesRequireFullValidationMethods,
)
from .only_reviewed_readiness_change_is_scoped import OnlyReviewedReadinessChangeIsScopedMethods


class ValidationScopeTests(
    OnlyReviewedReadinessChangeIsScopedMethods,
    FullGuardReceiptHookSourcesRequireFullValidationMethods,
    unittest.TestCase,
):
    pass
