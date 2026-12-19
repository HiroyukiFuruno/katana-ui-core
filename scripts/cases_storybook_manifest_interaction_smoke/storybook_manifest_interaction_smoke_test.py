from __future__ import annotations
import unittest
from .rejects_text_zero_distance_drag_with_selection_payload import (
    RejectsTextZeroDistanceDragWithSelectionPayloadMethods,
)
from .rejects_unverified_manifest_entry import RejectsUnverifiedManifestEntryMethods


class StorybookManifestInteractionSmokeTest(
    RejectsUnverifiedManifestEntryMethods,
    RejectsTextZeroDistanceDragWithSelectionPayloadMethods,
    unittest.TestCase,
):
    pass
