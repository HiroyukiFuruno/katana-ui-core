from __future__ import annotations
import sys
from pathlib import Path

module_dir = str(Path(__file__).resolve().parent)
if module_dir not in sys.path:
    sys.path.insert(0, module_dir)

import unittest
from cases_full_guard_receipt_full_guard_receipt_tests import FullGuardReceiptTests


if __name__ == "__main__":
    unittest.main()
