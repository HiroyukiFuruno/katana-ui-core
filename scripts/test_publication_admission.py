from __future__ import annotations

import copy
import importlib.util
import sys
import unittest
from pathlib import Path


REPO = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(REPO / "scripts/release"))
_spec = importlib.util.spec_from_file_location("assert_publication_admission", REPO / "scripts/release/assert-publication-admission.py")
assert _spec and _spec.loader
admission = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(admission)


SHA = "a" * 40
HEAD = "b" * 40
REPOSITORY = "HiroyukiFuruno/katana-ui-core"


def pull_request(**overrides: object) -> dict[str, object]:
    payload: dict[str, object] = {
        "number": 163,
        "merged": True,
        "merged_at": "2026-11-29T00:00:00Z",
        "merge_commit_sha": SHA,
        "base": {"ref": "master"},
        "head": {"ref": "release/v0.7.0", "sha": HEAD, "repo": {"full_name": REPOSITORY}},
    }
    payload.update(overrides)
    return payload


def closed_event(pr: dict[str, object] | None = None) -> dict[str, object]:
    return {"action": "closed", "pull_request": pr or pull_request()}


class PublicationAdmissionTests(unittest.TestCase):
    def test_release_workflow_admits_before_native_tools_without_retesting_contracts(self) -> None:
        source = (REPO / ".github/workflows/release.yml").read_text(encoding="utf-8")
        self.assertNotIn("native-contract:", source)
        self.assertNotIn("run: just VERSION=", source)
        self.assertNotIn("docker build", source)
        self.assertIn("refusing post-merge test rerun", source)
        self.assertIn("--name kuc-trusted-metadata-attestation", source)
        self.assertIn("metadata-attestation-admission.yml/runs?event=pull_request_target", source)
        self.assertIn("scripts/release/trusted_metadata_admission.py verify-publication", source)
        self.assertIn('--pr-number "${PR_NUMBER}"', source)
        trusted_runs = source.split("metadata-attestation-admission.yml/runs?", 1)[1].split(" --jq", 1)[0]
        self.assertIn("event=pull_request_target&status=success&head_sha=${PR_HEAD_SHA}&per_page=100", trusted_runs)
        self.assertNotIn("--name kuc-release-metadata-attestation", source)
        self.assertNotIn("scripts/release/metadata_pipeline.py verify-publication", source)
        self.assertIn("release evidence reuse unavailable; refusing post-merge test rerun.", source)
        self.assertIn("verify-admission", (REPO / "scripts/release/trusted_metadata_admission_verify_admission.py").read_text(encoding="utf-8"))
        self.assertIn('--attestation "${candidate_dir}/metadata-attestation.json"', source)
        self.assertLess(
            source.index("verify-reusable-release-evidence.py"),
            source.index("scripts/release/trusted_metadata_admission.py verify-publication"),
        )
        self.assertIn("needs: candidate-admission", source)
        self.assertLess(
            source.index("run: python3 scripts/release/assert-publication-admission.py"),
            source.index("native-tools:"),
        )

    def test_normal_merged_release_pr_is_resolved(self) -> None:
        result = admission.parse_closed_event(closed_event(), REPOSITORY, SHA)
        self.assertEqual(result["number"], 163)
        self.assertEqual(result["head_sha"], HEAD)

    def test_manual_dispatch_resolves_one_associated_merged_pr(self) -> None:
        result = admission.parse_dispatch_candidates([pull_request()], REPOSITORY, SHA)
        self.assertEqual(result[0]["number"], 163)

    def test_wrong_repository_ref_sha_and_unmerged_candidates_are_rejected(self) -> None:
        cases = [
            {"head": {"ref": "release/v0.7.0", "sha": HEAD, "repo": {"full_name": "attacker/repo"}}},
            {"head": {"ref": "feature/example", "sha": HEAD, "repo": {"full_name": REPOSITORY}}},
            {"merge_commit_sha": "c" * 40},
            {"merged": False, "merged_at": None},
        ]
        for changes in cases:
            with self.subTest(changes=changes):
                candidate = pull_request()
                candidate.update(changes)
                with self.assertRaises(ValueError):
                    admission.parse_closed_event(closed_event(candidate), REPOSITORY, SHA)

    def test_unreviewed_candidate_is_rejected_when_review_state_is_present(self) -> None:
        candidate = pull_request(reviewed=False)
        with self.assertRaises(ValueError):
            admission.parse_dispatch_candidates([candidate], REPOSITORY, SHA)

    def test_dispatch_rejects_none_or_ambiguous_candidates(self) -> None:
        with self.assertRaises(ValueError):
            admission.parse_dispatch_candidates([], REPOSITORY, SHA)
        second = copy.deepcopy(pull_request())
        second["number"] = 164
        with self.assertRaises(ValueError):
            admission.parse_dispatch_candidates([pull_request(), second], REPOSITORY, SHA)

    def test_invalid_expected_sha_fails_closed(self) -> None:
        with self.assertRaises(ValueError):
            admission.parse_closed_event(closed_event(), REPOSITORY, "not-a-sha")


if __name__ == "__main__":
    unittest.main()
