from __future__ import annotations
import unittest
from cases_receipt_refresh_subprocess.receipt_refresh_subprocess_tests import ReceiptRefreshSubprocessTests


"""Isolated subprocess protocol test; this is not a product E2E test.

It executes the candidate CLIs in a disposable Git repository.  The product
pipeline and GitHub API are intentionally fixture-backed, while the receipt
producer, refresh command, full-gate verifier, and publication admission
script run as real child processes without Python mocks.
"""

if __name__ == "__main__":
    unittest.main()
