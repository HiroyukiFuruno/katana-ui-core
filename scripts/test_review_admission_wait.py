from __future__ import annotations

from pathlib import Path
import subprocess
import sys
import types
import unittest
from unittest.mock import patch


sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts/release"))
import verification_state as state


HEAD = "a" * 40


class ReviewAdmissionWaitTests(unittest.TestCase):
    def test_waits_for_running_review_then_admits_same_head(self) -> None:
        observations = iter([
            {"review_status": "running", "review_complete": False, "unresolved_threads": 0},
            {"review_status": "completed", "review_complete": True, "unresolved_threads": 0},
        ])
        with patch("verification_state_latest_review_state.pr_head_sha", return_value=HEAD), patch("verification_state_latest_review_state.live_review_flags", side_effect=lambda *args: next(observations)
        ):
            clock = iter([0.0, 0.0])
            review = state.wait_for_review("owner/repository", 164, HEAD, monotonic=lambda: next(clock), sleep=lambda _: None)
        self.assertTrue(review["review_complete"])

    def test_waits_for_in_progress_review_then_admits_same_head(self) -> None:
        observations = iter([
            {"review_status": "in_progress", "review_complete": False, "unresolved_threads": 0},
            {"review_status": "completed", "review_complete": True, "unresolved_threads": 0},
        ])
        sleeps: list[float] = []
        clock = iter([0.0, 0.0, 10.0])
        with patch("verification_state_latest_review_state.pr_head_sha", return_value=HEAD), patch("verification_state_latest_review_state.live_review_flags", side_effect=lambda *_: next(observations)
        ):
            result = state.wait_for_review(
                "owner/repository", 164, HEAD, timeout_seconds=30, poll_seconds=10,
                monotonic=lambda: next(clock), sleep=sleeps.append,
            )
        self.assertTrue(result["review_complete"])
        self.assertEqual(sleeps, [10])

    def test_head_change_while_waiting_fails_closed_before_review_result(self) -> None:
        with patch("verification_state_latest_review_state.pr_head_sha", return_value="b" * 40), patch("verification_state_latest_review_state.live_review_flags"
        ) as review:
            with self.assertRaisesRegex(ValueError, "head changed"):
                state.wait_for_review("owner/repository", 164, HEAD, monotonic=lambda: 0)
        review.assert_not_called()

    def test_completed_review_with_unresolved_thread_does_not_become_admission(self) -> None:
        with patch("verification_state_latest_review_state.pr_head_sha", return_value=HEAD), patch("verification_state_latest_review_state.live_review_flags", return_value={
                "review_status": "completed", "review_complete": True, "unresolved_threads": 1,
            }
        ):
            review = state.wait_for_review("owner/repository", 164, HEAD, monotonic=lambda: 0)
        local = {
            "receipt_valid": True,
            "worktree_clean": True,
            "input_digest_matches": True,
            "pipeline_passed": True,
            "actual_head_sha": HEAD,
            "checkout_matches_expected": True,
            **review,
        }
        local["review_complete"] = review["review_complete"] is True and review["unresolved_threads"] == 0
        self.assertFalse(local["review_complete"])

    def test_terminal_review_failure_fails_without_sleep(self) -> None:
        with patch("verification_state_latest_review_state.pr_head_sha", return_value=HEAD), patch("verification_state_latest_review_state.live_review_flags", return_value={"review_status": "failed"}
        ):
            with self.assertRaisesRegex(ValueError, "automatic review failed"):
                state.wait_for_review("owner/repository", 164, HEAD, monotonic=lambda: 0, sleep=lambda _: self.fail("slept"))

    def test_missing_review_receipt_waits_then_accepts_completed_review(self) -> None:
        observations = iter([
            {"review_status": None, "review_complete": False, "unresolved_threads": 0},
            {"review_status": "completed", "review_complete": True, "unresolved_threads": 0},
        ])
        sleeps: list[float] = []
        clock = iter([0.0, 0.0])
        with patch("verification_state_latest_review_state.pr_head_sha", return_value=HEAD), patch("verification_state_latest_review_state.live_review_flags", side_effect=lambda *_: next(observations)
        ):
            result = state.wait_for_review(
                "owner/repository", 164, HEAD, timeout_seconds=30, poll_seconds=10,
                monotonic=lambda: next(clock), sleep=sleeps.append,
            )
        self.assertTrue(result["review_complete"])
        self.assertEqual(sleeps, [10])

    def test_timeout_waiting_for_in_progress_review_fails_closed(self) -> None:
        with patch("verification_state_latest_review_state.pr_head_sha", return_value=HEAD), patch("verification_state_latest_review_state.live_review_flags", return_value={"review_status": "in_progress"}):
            clock = iter([0.0, 5.0])
            with self.assertRaisesRegex(ValueError, "timed out"):
                state.wait_for_review("owner/repository", 164, HEAD, timeout_seconds=5, monotonic=lambda: next(clock))

    def test_unexpected_review_state_fails_without_sleep(self) -> None:
        with patch("verification_state_latest_review_state.pr_head_sha", return_value=HEAD), patch("verification_state_latest_review_state.live_review_flags", return_value={"review_status": "indeterminate"}
        ):
            with self.assertRaisesRegex(ValueError, "unexpected state"):
                state.wait_for_review("owner/repository", 164, HEAD, monotonic=lambda: 0, sleep=lambda _: self.fail("slept"))

    def test_review_api_failure_propagates_without_admission(self) -> None:
        with patch("verification_state_latest_review_state.pr_head_sha", return_value=HEAD), patch("verification_state_latest_review_state.live_review_flags", side_effect=subprocess.CalledProcessError(1, ["gh", "api"])
        ):
            with self.assertRaises(subprocess.CalledProcessError):
                state.wait_for_review("owner/repository", 164, HEAD, monotonic=lambda: 0)

    def test_rechecks_head_before_each_poll_and_rejects_update(self) -> None:
        sleeps: list[float] = []
        with patch("verification_state_latest_review_state.pr_head_sha", side_effect=[HEAD, "b" * 40]), patch("verification_state_latest_review_state.live_review_flags", return_value={"review_status": "in_progress"}
        ) as review:
            clock = iter([0.0, 0.0])
            with self.assertRaisesRegex(ValueError, "head changed"):
                state.wait_for_review(
                    "owner/repository", 164, HEAD, timeout_seconds=30, poll_seconds=10,
                    monotonic=lambda: next(clock), sleep=sleeps.append,
                )
        self.assertEqual(sleeps, [10])
        self.assertEqual(review.call_count, 1)

    def test_inspect_executes_without_wait_for_review_option(self) -> None:
        local = {
            "receipt_valid": True,
            "worktree_clean": True,
            "input_digest_matches": True,
            "pipeline_passed": True,
            "local_context_matches": True,
            "actual_head_sha": HEAD,
        }
        review = {
            "review_complete": True,
            "review_status": "completed",
            "unresolved_threads": 0,
            "review_head_sha": HEAD,
        }
        ci_module = types.ModuleType("ci_verification_state")
        ci_module.inspect_ci = lambda *_: {"full_ci_passed": True, "evidence": ["fixture"]}
        with patch("verification_state_main.verify_local_receipt", return_value=local), patch("verification_state_main.pr_head_sha", return_value=HEAD
        ), patch("verification_state_main.live_review_flags", return_value=review), patch.dict(
            sys.modules, {"ci_verification_state": ci_module}
        ), patch.object(
            sys, "argv", ["verification_state.py", "inspect", "--repository", "owner/repository", "--pr-number", "166"]
        ):
            self.assertEqual(state.main(), 0)


if __name__ == "__main__":
    unittest.main()
