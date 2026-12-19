from __future__ import annotations
import json
from guardrails.rust_source import read_module
from typing import Any
from .context import AUDIT_STATUSES, MANIFEST_PATH, OPERATION_KINDS, SURROGATE_FLAGS, TEST_REFERENCE_KEYS


class FailuresMethods:
    def failures(self) -> list[str]:
        path = self.root / MANIFEST_PATH
        if not path.exists():
            return [f"{MANIFEST_PATH}: Storybook 77 UI interaction manifest is missing"]
        try:
            manifest = json.loads(read_module(path))
        except json.JSONDecodeError as error:
            return [f"{MANIFEST_PATH}: invalid JSON: {error}"]

        failures: list[str] = []
        failures.extend(self.policy_failures(manifest))
        entries = manifest.get("ui")
        if not isinstance(entries, list):
            return failures + [f"{MANIFEST_PATH}: `ui` must be an array"]

        pages = [entry.get("page") for entry in entries if isinstance(entry, dict)]
        failures.extend(self.page_coverage_failures(pages))
        for entry in entries:
            if not isinstance(entry, dict):
                failures.append(f"{MANIFEST_PATH}: every ui entry must be an object")
                continue
            failures.extend(self.entry_failures(entry, manifest))
        return failures

    def policy_failures(self, manifest: dict[str, Any]) -> list[str]:
        policy = manifest.get("policy")
        if not isinstance(policy, dict):
            return [f"{MANIFEST_PATH}: `policy` must be an object"]
        failures: list[str] = []
        if policy.get("harness_scope") != "core_public_api_harness":
            failures.append(
                f"{MANIFEST_PATH}: policy.harness_scope must be core_public_api_harness"
            )
        for flag in SURROGATE_FLAGS:
            if policy.get(flag) is not False:
                failures.append(f"{MANIFEST_PATH}: policy.{flag} must be false")
        return failures

    def page_coverage_failures(self, pages: list[Any]) -> list[str]:
        expected = set(self.required_pages)
        actual = {page for page in pages if isinstance(page, str)}
        failures = [
            f"{MANIFEST_PATH}: required page missing from manifest: {page}"
            for page in sorted(expected - actual)
        ]
        failures.extend(
            f"{MANIFEST_PATH}: manifest page is not in requirements.rs: {page}"
            for page in sorted(actual - expected)
        )
        if len(pages) != len(set(pages)):
            failures.append(f"{MANIFEST_PATH}: duplicate ui.page entries are not allowed")
        return failures

    def entry_failures(self, entry: dict[str, Any], manifest: dict[str, Any]) -> list[str]:
        page = entry.get("page", "<missing>")
        failures: list[str] = []
        engine = entry.get("engine")
        engine_defaults = {}
        defaults_by_engine = manifest.get("defaults_by_engine")
        if isinstance(defaults_by_engine, dict) and isinstance(engine, str):
            default_value = defaults_by_engine.get(engine)
            if isinstance(default_value, dict):
                engine_defaults = default_value
        required_lists = (
            "public_props_options",
            "state",
            "action",
            "event",
            "callback",
            "required_operations",
            "evidence",
        )
        for key in required_lists:
            value = entry.get(key, engine_defaults.get(key))
            if not isinstance(value, list) or not value:
                failures.append(f"{MANIFEST_PATH}: {page}.{key} must be a non-empty array")
        gaps = entry.get("gaps")
        if not isinstance(gaps, list):
            failures.append(f"{MANIFEST_PATH}: {page}.gaps must be an array")
        operations = set(entry.get("required_operations", engine_defaults.get("required_operations", [])))
        unknown_operations = sorted(operations - OPERATION_KINDS)
        if unknown_operations:
            failures.append(
                f"{MANIFEST_PATH}: {page}.required_operations has unknown operation(s): "
                + ", ".join(unknown_operations)
            )
        tests = entry.get("tests", engine_defaults.get("tests"))
        if not isinstance(tests, dict):
            failures.append(f"{MANIFEST_PATH}: {page}.tests must be an object")
        else:
            for key in TEST_REFERENCE_KEYS:
                value = tests.get(key)
                if not isinstance(value, list) or not value:
                    failures.append(
                        f"{MANIFEST_PATH}: {page}.tests.{key} must be a non-empty array"
                    )
                    continue
                failures.extend(self.test_reference_failures(page, key, value))
            failures.extend(self.manual_pending_test_failures(page, gaps, tests))
        failures.extend(self.manual_pending_acceptance_contract_failures(page, gaps, entry))
        status = entry.get("audit_status")
        if status not in AUDIT_STATUSES:
            failures.append(
                f"{MANIFEST_PATH}: {page}.audit_status must be one of "
                + ", ".join(sorted(AUDIT_STATUSES))
            )
        if status == "verified" and gaps:
            failures.append(f"{MANIFEST_PATH}: {page} cannot be verified while gaps remain")
        if status != "verified" and gaps == []:
            failures.append(f"{MANIFEST_PATH}: {page}.gaps must explain remaining audit work")
        failures.extend(self.page_evidence_failures(page, entry.get("evidence", [])))
        return failures

    @staticmethod
    def manual_pending_test_failures(
        page: Any,
        gaps: Any,
        tests: dict[str, Any],
    ) -> list[str]:
        if not isinstance(page, str) or not isinstance(gaps, list):
            return []
        if not any(
            isinstance(gap, str) and "manual_acceptance_pending" in gap for gap in gaps
        ):
            return []
        guard = tests.get("guard")
        guard_text = "\n".join(item for item in guard if isinstance(item, str))
        required = (
            "scripts/storybook_manual_acceptance_smoke.py",
            "scripts/test_storybook_manual_acceptance_smoke.py",
        )
        return [
            f"{MANIFEST_PATH}: {page} manual pending tests.guard must include {needle}"
            for needle in required
            if needle not in guard_text
        ]
