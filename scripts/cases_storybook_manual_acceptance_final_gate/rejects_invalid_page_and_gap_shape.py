from __future__ import annotations
import tempfile
from pathlib import Path
from storybook_manual_acceptance_final_gate import (
    APPROVAL_LOG_PATH,
    EVIDENCE_PATH,
    manual_acceptance_final_gate_failures,
)
from .manifest import write_manifest


class RejectsInvalidPageAndGapShapeMethods:
    def test_rejects_invalid_page_and_gap_shape(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            manifest = Path(tmp) / "manifest.json"
            write_manifest(manifest, '"ui":[{"page":"","gaps":{}}]')

            failures = manual_acceptance_final_gate_failures(manifest)

            self.assertEqual(
                [
                    f"{manifest}: ui[0].page must be a non-empty string",
                    f"{manifest}: ui[0].gaps must be a list",
                ],
                failures,
            )
