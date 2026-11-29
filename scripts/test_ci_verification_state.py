from __future__ import annotations

import copy
import sys
import unittest
from pathlib import Path


REPO = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(REPO / "scripts/release"))
import ci_verification_state as state


HEAD = "a" * 40
REPOSITORY = "HiroyukiFuruno/katana-ui-core"


def fixture() -> tuple[dict[str, object], dict[str, dict[str, object]]]:
    rollup: list[dict[str, object]] = []
    metadata: dict[str, dict[str, object]] = {}
    for index, (workflow, name) in enumerate(state.REQUIRED_CHECKS, start=1):
        run_id = str(index)
        url = f"https://github.com/{REPOSITORY}/actions/runs/{run_id}"
        rollup.append({"name": name, "status": "COMPLETED", "conclusion": "SUCCESS", "detailsUrl": url, "completedAt": f"2026-11-29T00:00:0{index}Z"})
        metadata[run_id] = {"head_sha": HEAD, "event": "pull_request", "path": f".github/workflows/{workflow}", "repository": {"full_name": REPOSITORY}, "status": "completed", "conclusion": "success", "created_at": f"2026-11-29T00:00:{index:02d}Z", "run_attempt": 1}
    return {"headRefOid": HEAD, "statusCheckRollup": rollup}, metadata


class CiVerificationStateTests(unittest.TestCase):
    def test_skipped_duplicate_does_not_hide_active_preflight(self) -> None:
        pull_request, metadata = fixture()
        active = pull_request["statusCheckRollup"][-1]
        active["detailsUrl"] = f"https://github.com/{REPOSITORY}/actions/runs/7/job/100"
        skipped = copy.deepcopy(active)
        skipped["detailsUrl"] = f"https://github.com/{REPOSITORY}/actions/runs/7/job/200"
        skipped["conclusion"] = "SKIPPED"
        pull_request["statusCheckRollup"].append(skipped)
        self.assertTrue(state.parse_ci_state(REPOSITORY, HEAD, pull_request, metadata)["full_ci_passed"])
        active["conclusion"] = "FAILURE"
        self.assertFalse(state.parse_ci_state(REPOSITORY, HEAD, pull_request, metadata)["full_ci_passed"])

    def test_all_seven_checks_are_sha_bound_and_pass(self) -> None:
        pull_request, metadata = fixture()
        result = state.parse_ci_state(REPOSITORY, HEAD, pull_request, metadata)
        self.assertIs(result["full_ci_passed"], True)
        self.assertEqual(len(result["evidence"]), 7)

    def test_stale_pr_head_rejects_even_when_checks_pass(self) -> None:
        pull_request, metadata = fixture()
        pull_request["headRefOid"] = "b" * 40
        result = state.parse_ci_state(REPOSITORY, HEAD, pull_request, metadata)
        self.assertIs(result["full_ci_passed"], False)
        self.assertIn("head does not match", " ".join(result["reasons"]))

    def test_missing_required_check_rejects(self) -> None:
        pull_request, metadata = fixture()
        pull_request["statusCheckRollup"] = pull_request["statusCheckRollup"][:-1]  # type: ignore[index]
        result = state.parse_ci_state(REPOSITORY, HEAD, pull_request, metadata)
        self.assertIs(result["full_ci_passed"], False)
        self.assertIn("missing required check", " ".join(result["reasons"]))

    def test_pending_failure_and_skipped_conclusions_reject(self) -> None:
        for status, conclusion in (("IN_PROGRESS", None), ("COMPLETED", "FAILURE"), ("COMPLETED", "SKIPPED")):
            with self.subTest(status=status, conclusion=conclusion):
                pull_request, metadata = fixture()
                entry = pull_request["statusCheckRollup"][0]  # type: ignore[index]
                entry["status"] = status
                entry["conclusion"] = conclusion
                result = state.parse_ci_state(REPOSITORY, HEAD, pull_request, metadata)
                self.assertIs(result["full_ci_passed"], False)

    def test_latest_duplicate_check_is_used(self) -> None:
        pull_request, metadata = fixture()
        older = copy.deepcopy(pull_request["statusCheckRollup"][0])  # type: ignore[index]
        older["detailsUrl"] = f"https://github.com/{REPOSITORY}/actions/runs/99"
        older["completedAt"] = "2026-11-28T23:00:00Z"
        pull_request["statusCheckRollup"] = [older, *pull_request["statusCheckRollup"]]  # type: ignore[index]
        metadata["99"] = {"head_sha": HEAD, "event": "pull_request", "path": ".github/workflows/test-and-build.yml", "repository": {"full_name": REPOSITORY}}
        result = state.parse_ci_state(REPOSITORY, HEAD, pull_request, metadata)
        self.assertIs(result["full_ci_passed"], True)

        latest = copy.deepcopy(pull_request["statusCheckRollup"][1])  # type: ignore[index]
        latest["detailsUrl"] = f"https://github.com/{REPOSITORY}/actions/runs/100"
        latest["completedAt"] = "2026-11-29T01:00:00Z"
        latest["conclusion"] = "FAILURE"
        pull_request["statusCheckRollup"] = [older, latest, *pull_request["statusCheckRollup"][2:]]  # type: ignore[index]
        metadata["100"] = metadata["1"]
        result = state.parse_ci_state(REPOSITORY, HEAD, pull_request, metadata)
        self.assertIs(result["full_ci_passed"], False)

    def test_new_in_progress_check_beats_old_success(self) -> None:
        pull_request, metadata = fixture()
        old = copy.deepcopy(pull_request["statusCheckRollup"][0])  # type: ignore[index]
        old["completedAt"] = "2026-11-29T01:00:00Z"
        old["startedAt"] = "2026-11-29T00:00:00Z"
        new = copy.deepcopy(old)
        new["detailsUrl"] = f"https://github.com/{REPOSITORY}/actions/runs/101"
        new["startedAt"] = "2026-11-29T02:00:00Z"
        new["completedAt"] = "0001-01-01T00:00:00Z"
        new["status"] = "IN_PROGRESS"
        new["conclusion"] = None
        pull_request["statusCheckRollup"] = [old, new, *pull_request["statusCheckRollup"][1:]]  # type: ignore[index]
        metadata["101"] = metadata["1"]
        result = state.parse_ci_state(REPOSITORY, HEAD, pull_request, metadata)
        self.assertIs(result["full_ci_passed"], False)

    def test_new_queued_check_without_start_timestamp_beats_old_success(self) -> None:
        pull_request, metadata = fixture()
        old = copy.deepcopy(pull_request["statusCheckRollup"][0])  # type: ignore[index]
        old["startedAt"] = "0001-01-01T00:00:00Z"
        old["completedAt"] = "2026-11-29T01:00:00Z"
        old["detailsUrl"] = "https://github.com/HiroyukiFuruno/katana-ui-core/actions/runs/201"
        new = copy.deepcopy(old)
        new["startedAt"] = "0001-01-01T00:00:00Z"
        new["completedAt"] = "0001-01-01T00:00:00Z"
        new["detailsUrl"] = "https://github.com/HiroyukiFuruno/katana-ui-core/actions/runs/202"
        new["status"] = "QUEUED"
        new["conclusion"] = None
        pull_request["statusCheckRollup"] = [old, new, *pull_request["statusCheckRollup"][1:]]  # type: ignore[index]
        metadata["201"] = copy.deepcopy(metadata["1"])
        metadata["201"]["created_at"] = "2026-11-29T01:00:00Z"
        metadata["202"] = copy.deepcopy(metadata["1"])
        metadata["202"]["created_at"] = "2026-11-29T02:00:00Z"
        result = state.parse_ci_state(REPOSITORY, HEAD, pull_request, metadata)
        self.assertIs(result["full_ci_passed"], False)

    def test_preflight_enospc_means_six_successes_do_not_pass(self) -> None:
        pull_request, metadata = fixture()
        preflight = pull_request["statusCheckRollup"][-1]  # type: ignore[index]
        preflight["conclusion"] = "FAILURE"
        result = state.parse_ci_state(REPOSITORY, HEAD, pull_request, metadata)
        self.assertIs(result["full_ci_passed"], False)
        self.assertEqual(sum(1 for check in result["checks"].values() if check["passed"]), 6)

    def test_run_metadata_must_match_repository_event_and_workflow_path(self) -> None:
        for field, value in (("head_sha", "b" * 40), ("event", "workflow_dispatch"), ("path", ".github/workflows/other.yml"), ("repository", {"full_name": "attacker/repo"}), ("repository", "HiroyukiFuruno/katana-ui-core")):
            with self.subTest(field=field):
                pull_request, metadata = fixture()
                metadata["1"][field] = value
                result = state.parse_ci_state(REPOSITORY, HEAD, pull_request, metadata)
                self.assertIs(result["full_ci_passed"], False)
                self.assertIn("inconsistent run metadata", " ".join(result["reasons"]))

    def test_external_details_url_is_not_accepted(self) -> None:
        pull_request, metadata = fixture()
        pull_request["statusCheckRollup"][0]["detailsUrl"] = "https://attacker.example/actions/runs/1"  # type: ignore[index]
        result = state.parse_ci_state(REPOSITORY, HEAD, pull_request, metadata)
        self.assertIs(result["full_ci_passed"], False)

    def test_workflow_run_status_and_conclusion_are_required(self) -> None:
        for field, value in (("status", "in_progress"), ("conclusion", "failure")):
            with self.subTest(field=field):
                pull_request, metadata = fixture()
                metadata["1"][field] = value
                result = state.parse_ci_state(REPOSITORY, HEAD, pull_request, metadata)
                self.assertIs(result["full_ci_passed"], False)


if __name__ == "__main__":
    unittest.main()
