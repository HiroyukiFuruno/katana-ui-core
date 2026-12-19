from __future__ import annotations
import unittest
from .code_review_receipt_requires_completed_matching_head import (
    CodeReviewReceiptRequiresCompletedMatchingHeadMethods,
)
from .merge_requires_true_ci_result import MergeRequiresTrueCiResultMethods


class VerificationStateTests(
    CodeReviewReceiptRequiresCompletedMatchingHeadMethods,
    MergeRequiresTrueCiResultMethods,
    unittest.TestCase,
):
    pass
