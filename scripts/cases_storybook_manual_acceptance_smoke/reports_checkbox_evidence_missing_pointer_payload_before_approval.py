from __future__ import annotations
import json
import tempfile
from pathlib import Path
from storybook_manual_acceptance_smoke import (
    manual_acceptance_evidence_report,
    manual_acceptance_evidence_report_failures,
    manual_acceptance_smoke_failures,
)
from .required_operations_for import (
    acceptance_observations_for,
    command_for,
    minimum_observation_frames_for,
    smoke_command_for,
    write_manifest,
)


class ReportsCheckboxEvidenceMissingPointerPayloadBeforeApprovalMethods:
    def test_reports_checkbox_evidence_missing_pointer_payload_before_approval(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = write_manifest(root, pages=("checkbox",))
            evidence = root / "evidence.json"
            evidence.write_text(
                json.dumps(
                    [
                        {
                            "page": "checkbox",
                            "command": command_for("checkbox"),
                            "smoke_command": smoke_command_for("checkbox"),
                            "minimum_observation_frames": minimum_observation_frames_for(
                                "checkbox"
                            ),
                            "acceptance_observations": acceptance_observations_for(
                                "checkbox"
                            ),
                            "audit_evidence": [
                                {
                                    "check": "checkbox_pointer_checks_both_rows",
                                    "passed": True,
                                }
                            ],
                        }
                    ]
                ),
                encoding="utf-8",
            )

            failures = manual_acceptance_evidence_report_failures(manifest, evidence)

            self.assertIn(
                "checkbox: manual acceptance evidence checkbox_pointer_checks_both_rows must include operation_kind pointer",
                failures,
            )
            self.assertIn(
                "checkbox: manual acceptance evidence checkbox_pointer_checks_both_rows must include action checkbox_toggle",
                failures,
            )
            self.assertIn(
                "checkbox: manual acceptance evidence checkbox_pointer_checks_both_rows must include event checked_changed",
                failures,
            )
            self.assertIn(
                "checkbox: manual acceptance evidence checkbox_pointer_checks_both_rows must include positive body_pixel_diff",
                failures,
            )
