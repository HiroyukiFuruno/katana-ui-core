from __future__ import annotations
import tempfile
from pathlib import Path
from storybook_manual_acceptance_approve import approve_manual_acceptance
from .blocked_manifest import write_approval, write_evidence, write_ledger
from .evidence_item_for import write_manifest


class RejectsMultiplePagesAtOnceMethods:
    def test_rejects_multiple_pages_at_once(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root)
            ledger = write_ledger(root)
            evidence = write_evidence(root)
            approval = write_approval(root)

            with self.assertRaisesRegex(ValueError, "one page at a time"):
                approve_manual_acceptance(manifest, ledger, evidence, approval, {"text", "checkbox"})
