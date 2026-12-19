from __future__ import annotations
from typing import Any
from .context import MANIFEST_PATH, PAGE_EVIDENCE_REQUIREMENTS


class ManualPendingAcceptanceContractFailuresMethods:
    @staticmethod
    def manual_pending_acceptance_contract_failures(
        page: Any,
        gaps: Any,
        entry: dict[str, Any],
    ) -> list[str]:
        if not isinstance(page, str) or not isinstance(gaps, list):
            return []
        if not any(
            isinstance(gap, str) and "manual_acceptance_pending" in gap for gap in gaps
        ):
            return []
        failures: list[str] = []
        for key in ("acceptance_checks", "acceptance_observations"):
            value = entry.get(key)
            if not isinstance(value, list) or not value:
                failures.append(
                    f"{MANIFEST_PATH}: {page}.{key} must be a non-empty array while manual acceptance is pending"
                )
        frames = entry.get("minimum_observation_frames")
        if not isinstance(frames, int) or frames <= 0:
            failures.append(
                f"{MANIFEST_PATH}: {page}.minimum_observation_frames must be a positive integer while manual acceptance is pending"
            )
        return failures

    @staticmethod
    def page_evidence_failures(page: Any, evidence: Any) -> list[str]:
        if not isinstance(page, str):
            return []
        required = PAGE_EVIDENCE_REQUIREMENTS.get(page, ())
        if not required:
            return []
        evidence_text = "\n".join(item for item in evidence if isinstance(item, str))
        return [
            f"{MANIFEST_PATH}: {page} evidence must include {needle}"
            for needle in required
            if needle not in evidence_text
        ]

    def test_reference_failures(self, page: Any, key: str, references: list[Any]) -> list[str]:
        failures: list[str] = []
        for reference in references:
            if not isinstance(reference, str) or not reference.strip():
                failures.append(
                    f"{MANIFEST_PATH}: {page}.tests.{key} entries must be non-empty strings"
                )
                continue
            if "<page>" in reference:
                failures.append(
                    f"{MANIFEST_PATH}: {page}.tests.{key} must not use <page> placeholders"
                )
                continue
            if reference.startswith(("shared:", "source:")):
                continue
            if not (self.root / reference).exists():
                failures.append(
                    f"{MANIFEST_PATH}: {page}.tests.{key} reference does not exist: {reference}"
                )
        return failures
