from __future__ import annotations
import unittest
from .manifest_pending_entries_require_dependency_metadata import (
    ManifestPendingEntriesRequireDependencyMetadataMethods,
)
from .queue_contains_only_manual_acceptance_pending_pages import (
    QueueContainsOnlyManualAcceptancePendingPagesMethods,
)


class StorybookManualAcceptanceQueueTest(
    QueueContainsOnlyManualAcceptancePendingPagesMethods,
    ManifestPendingEntriesRequireDependencyMetadataMethods,
    unittest.TestCase,
):
    pass
