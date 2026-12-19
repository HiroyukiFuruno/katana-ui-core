from __future__ import annotations
import unittest
from cases_full_guard_receipt_rejects_llvm_profile_and_c_compiler_drift import (
    RejectsLlvmProfileAndCCompilerDriftMethods,
)
from cases_full_guard_receipt_set_up import SetUpMethods


class FullGuardReceiptTests(
    SetUpMethods,
    RejectsLlvmProfileAndCCompilerDriftMethods,
    unittest.TestCase,
):
    pass
