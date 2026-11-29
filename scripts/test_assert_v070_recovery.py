from __future__ import annotations

import copy
import importlib.util
import sys
import unittest
from pathlib import Path


REPO = Path(__file__).resolve().parents[1]
MODULE_PATH = REPO / "scripts/release/assert-v070-recovery.py"
SPEC = importlib.util.spec_from_file_location("assert_v070_recovery", MODULE_PATH)
assert SPEC and SPEC.loader
MODULE = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = MODULE
SPEC.loader.exec_module(MODULE)


def pull_request(**overrides: object) -> dict[str, object]:
    payload: dict[str, object] = {
        "number": 163,
        "state": "MERGED",
        "baseRefName": "master",
        "headRefName": "release/v0.7.0",
        "headRefOid": "cdfe18a0d32f2ad85054ccb39044d00dc64fb327",
        "mergeCommit": {"oid": "55b299399d1dee2b605db8d8b6f59ffdbd16cf0b"},
    }
    payload.update(overrides)
    return payload


class RecoveryCandidateTests(unittest.TestCase):
    def test_accepts_only_the_fixed_merged_pr(self) -> None:
        MODULE.validate_pull_request(pull_request(), "HiroyukiFuruno/katana-ui-core")

    def test_rejects_any_pr_identity_drift(self) -> None:
        for changes in (
            {"number": 164},
            {"state": "OPEN"},
            {"baseRefName": "release/v0.7.0"},
            {"headRefName": "release/recovery-v0.7.0"},
            {"headRefOid": "a" * 40},
            {"mergeCommit": {"oid": "b" * 40}},
        ):
            with self.subTest(changes=changes):
                payload = copy.deepcopy(pull_request())
                payload.update(changes)
                with self.assertRaises(ValueError):
                    MODULE.validate_pull_request(payload, "HiroyukiFuruno/katana-ui-core")

    def test_rejects_a_different_repository(self) -> None:
        with self.assertRaises(ValueError):
            MODULE.validate_pull_request(pull_request(), "attacker/repository")

    def test_recovery_workflow_has_no_inputs_and_separates_tools_from_source(self) -> None:
        workflow = (REPO / ".github/workflows/release.yml").read_text(encoding="utf-8")
        self.assertIn("workflow_dispatch:\n", workflow)
        self.assertNotIn("inputs:", workflow)
        self.assertIn("github.ref == 'refs/heads/master'", workflow)
        self.assertNotIn("refs/heads/release/recovery-v0.7.0", workflow)
        normal_jobs = workflow[
            workflow.index("  candidate-admission:") : workflow.index("  recover-v070-candidate-admission:")
        ]
        self.assertNotIn("workflow_dispatch", normal_jobs)
        self.assertEqual(normal_jobs.count("github.event.pull_request.merged == true"), 2)
        self.assertIn("needs: candidate-admission", normal_jobs)
        self.assertIn("ref: 55b299399d1dee2b605db8d8b6f59ffdbd16cf0b", workflow)
        self.assertIn("path: recovery-tools", workflow)
        self.assertIn("path: release-source", workflow)
        self.assertIn("RECOVERY_PR_HEAD_SHA: cdfe18a0d32f2ad85054ccb39044d00dc64fb327", workflow)
        self.assertIn('--expected-source-sha "${RECOVERY_PR_HEAD_SHA}"', workflow)
        self.assertIn("--revision \"${RECOVERY_SOURCE_SHA}\"", workflow)
        self.assertIn('(cd "${ARCHIVE_ROOT}" && sha256sum *.zip | sort)', workflow)
        self.assertIn('git tag -a "${RECOVERY_TAG}" "${RECOVERY_SOURCE_SHA}"', workflow)
        self.assertIn('existing_tag_sha="$(git ls-remote origin "refs/tags/${RECOVERY_TAG}^{}"', workflow)
        self.assertIn('gh release create "${RECOVERY_TAG}"', workflow)
        self.assertIn('--json isDraft --jq \'.isDraft\'', workflow)
        self.assertIn('bash scripts/release/publish-crates.sh "${RECOVERY_TAG}"', workflow)
        recovery_publish = workflow[workflow.index("recover-v070-publish:") :]
        self.assertNotIn("persist-credentials: false", recovery_publish)
        self.assertIn("dtolnay/rust-toolchain@", recovery_publish)
        self.assertLess(
            recovery_publish.index("Authenticate with crates.io"),
            recovery_publish.index("Create immutable release tag"),
        )
        self.assertLess(
            recovery_publish.index("Create draft GitHub Release"),
            recovery_publish.index("Publish the fixed source crate"),
        )
        self.assertLess(
            recovery_publish.index("Publish the fixed source crate"),
            recovery_publish.index("Publish GitHub Release after crates.io succeeds"),
        )
        self.assertIn('startsWith(github.event.pull_request.head.ref, \'release/v\')', (REPO / ".github/workflows/release.yml").read_text(encoding="utf-8"))
        self.assertIn(
            "github.event_name == 'pull_request' && !startsWith(github.head_ref, 'release/v')",
            (REPO / ".github/workflows/release-preflight.yml").read_text(encoding="utf-8"),
        )


if __name__ == "__main__":
    unittest.main()
