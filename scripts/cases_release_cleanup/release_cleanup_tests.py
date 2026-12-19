from __future__ import annotations
import unittest
from .production_cleanup_rejects_dirty_primary_checkout import (
    ProductionCleanupRejectsDirtyPrimaryCheckoutMethods,
)
from .repo import RepoMethods


class ReleaseCleanupTests(
    RepoMethods,
    ProductionCleanupRejectsDirtyPrimaryCheckoutMethods,
    unittest.TestCase,
):
    pass
