from __future__ import annotations
import subprocess
from pathlib import Path
import sys


class ProductionCleanupRejectsDirtyPrimaryCheckoutMethods:
    def test_production_cleanup_rejects_dirty_primary_checkout(self) -> None:
        repo, fixture, temporary = self._repo()
        try:
            fixture.create_release_branch(
                repo,
                "release/v0.3.1",
                merged_into_default=True,
                dirty_worktree=True,
                push_default=True,
            )
            script = Path(__file__).parent.parent.joinpath("release") / "cleanup-release-branches.py"
            probe = """
import importlib.util
import pathlib
import sys

script = pathlib.Path(sys.argv[2])
spec = importlib.util.spec_from_file_location("cleanup_release_branches", script)
if spec is None or spec.loader is None:
    raise SystemExit("failed to load cleanup module")
module = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = module
spec.loader.exec_module(module)
repo = pathlib.Path(sys.argv[1])
states = module.collect_branch_states(repo, "master", None)
state = states["release/v0.3.1"]
assert state.in_use and not state.clean, state
raise SystemExit(module.evaluate_and_cleanup(repo, "master", states))
"""
            result = subprocess.run(
                [sys.executable, "-c", probe, str(repo), str(script)],
                cwd=repo,
                env=fixture._git_env(),
                text=True,
                capture_output=True,
            )
            self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
            self.assertIn(
                "retain release/v0.3.1: dirty, in-use",
                result.stdout,
                result.stdout + result.stderr,
            )
            self.assertEqual(
                fixture._git_run(repo, "branch", "--show-current").stdout.strip(),
                "release/v0.3.1",
            )
        finally:
            temporary.cleanup()

    def test_retain_unmerged_release_branch(self) -> None:
        repo, fixture, temporary = self._repo()
        try:
            fixture.create_release_branch(
                repo,
                "release/v0.3.1",
                merged_into_default=False,
                push_default=False,
            )
            result = fixture.run_cleanup(repo, "v0.3.2")
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("retain release/v0.3.1: unmerged", result.stdout)
            branches = fixture._git_run(repo, "branch", "--list", "release/v0.3.1").stdout
            self.assertIn("release/v0.3.1", branches)
        finally:
            temporary.cleanup()

    def test_removes_squash_merged_release_branch_from_github_pr_status(self) -> None:
        repo, fixture, temporary = self._repo()
        try:
            fixture.create_squash_merged_release_branch(repo, "release/v0.3.1")
            tip = fixture._git_run(repo, "rev-parse", "release/v0.3.1").stdout.strip()
            result = fixture.run_cleanup_with_env(
                repo,
                "v0.3.2",
                FAKE_GH_MERGED_HEAD="release/v0.3.1",
                FAKE_GH_MERGED_OID=tip,
            )
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertIn("deleted local branch release/v0.3.1", result.stdout)
            self.assertNotIn("deleted remote branch origin/release/v0.3.1", result.stdout)
        finally:
            temporary.cleanup()

    def test_retain_same_named_release_branch_when_merged_pr_tip_is_stale(self) -> None:
        repo, fixture, temporary = self._repo()
        try:
            fixture.create_squash_merged_release_branch(repo, "release/v0.3.1")
            result = fixture.run_cleanup_with_env(
                repo,
                "v0.3.2",
                FAKE_GH_MERGED_HEAD="release/v0.3.1",
                FAKE_GH_MERGED_OID="old-release-tip",
            )
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("retain release/v0.3.1: unmerged", result.stdout)
        finally:
            temporary.cleanup()

    def test_retain_squash_merged_release_branch_when_pr_status_is_unavailable(self) -> None:
        repo, fixture, temporary = self._repo()
        try:
            fixture.create_squash_merged_release_branch(repo, "release/v0.3.1")
            result = fixture.run_cleanup_with_env(
                repo, "v0.3.2", FAKE_GH_PR_LIST_FAIL="1"
            )
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("retain release/v0.3.1: unmerged", result.stdout)
        finally:
            temporary.cleanup()
