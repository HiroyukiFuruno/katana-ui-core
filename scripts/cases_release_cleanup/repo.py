from __future__ import annotations
import tempfile
from pathlib import Path
from .release_cleanup_fixture import ReleaseCleanupFixture


class RepoMethods:
    def _repo(self) -> tuple[Path, ReleaseCleanupFixture, tempfile.TemporaryDirectory[str]]:
        temporary = tempfile.TemporaryDirectory(prefix="kuc-release-cleanup-")
        tmpdir = Path(temporary.name)
        fixture = ReleaseCleanupFixture(tmpdir)
        repo = fixture.setup_repository()
        return repo, fixture, temporary

    def test_removes_clean_merged_release_branch(self) -> None:
        repo, fixture, temporary = self._repo()
        try:
            fixture.create_release_branch(repo, "release/v0.3.1", merged_into_default=True)
            remote_tip = fixture._git_run(
                repo, "--git-dir", str(fixture.remote), "rev-parse", "refs/heads/release/v0.3.1"
            ).stdout.strip()
            result = fixture.run_cleanup(repo, "v0.3.2")
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertIn("deleted local branch release/v0.3.1", result.stdout)
            self.assertNotIn("deleted remote branch origin/release/v0.3.1", result.stdout)
            branches = fixture._git_run(repo, "branch").stdout
            remotes = fixture._git_run(repo, "branch", "-r").stdout
            self.assertNotIn("release/v0.3.1", branches)
            self.assertIn("origin/release/v0.3.1", remotes)
            retained_remote_tip = fixture._git_run(
                repo, "--git-dir", str(fixture.remote), "rev-parse", "refs/heads/release/v0.3.1"
            ).stdout.strip()
            self.assertEqual(retained_remote_tip, remote_tip)
        finally:
            temporary.cleanup()

    def test_default_cleanup_keeps_remote_only_unmerged_branch_without_failure(self) -> None:
        repo, fixture, temporary = self._repo()
        try:
            fixture.create_release_branch(
                repo,
                "release/v0.3.1",
                merged_into_default=False,
                push_default=False,
            )
            fixture._run(repo, "git", "branch", "-D", "release/v0.3.1")
            remote_tip = fixture._git_run(
                repo, "--git-dir", str(fixture.remote), "rev-parse", "refs/heads/release/v0.3.1"
            ).stdout.strip()
            result = fixture.run_cleanup(repo, "v0.3.2")
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            remotes = fixture._git_run(repo, "branch", "-r").stdout
            self.assertIn("origin/release/v0.3.1", remotes)
            retained_remote_tip = fixture._git_run(
                repo, "--git-dir", str(fixture.remote), "rev-parse", "refs/heads/release/v0.3.1"
            ).stdout.strip()
            self.assertEqual(retained_remote_tip, remote_tip)
        finally:
            temporary.cleanup()

    def test_remote_cleanup_is_explicit_and_deletes_local_and_remote_refs(self) -> None:
        repo, fixture, temporary = self._repo()
        try:
            fixture.create_release_branch(repo, "release/v0.3.1", merged_into_default=True)
            result = fixture.run_cleanup(repo, "v0.3.2", remote=True)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertIn("deleted local branch release/v0.3.1", result.stdout)
            self.assertIn("deleted remote branch origin/release/v0.3.1", result.stdout)
            refs = fixture._git_run(
                repo, "for-each-ref", "--format=%(refname)", "refs/heads/release", "refs/remotes/origin/release"
            ).stdout
            self.assertNotIn("release/v0.3.1", refs)
            self.assertEqual(
                fixture._git_run(
                    repo, "--git-dir", str(fixture.remote), "show-ref", "--verify", "--quiet", "refs/heads/release/v0.3.1", check=False
                ).returncode,
                1,
            )
        finally:
            temporary.cleanup()

    def test_removes_merged_branch_when_origin_head_tracking_ref_is_missing(self) -> None:
        repo, fixture, temporary = self._repo()
        try:
            fixture.create_release_branch(repo, "release/v0.3.1", merged_into_default=True)
            fixture._run(
                repo,
                "git",
                "symbolic-ref",
                "--delete",
                "refs/remotes/origin/HEAD",
            )

            result = fixture.run_cleanup(repo, "v0.3.2")

            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertIn("default branch detected: master", result.stdout)
            self.assertIn("deleted local branch release/v0.3.1", result.stdout)
            self.assertNotIn("deleted remote branch origin/release/v0.3.1", result.stdout)
            remotes = fixture._git_run(repo, "branch", "-r").stdout
            self.assertIn("origin/release/v0.3.1", remotes)
        finally:
            temporary.cleanup()

    def test_retain_dirty_release_branch(self) -> None:
        repo, fixture, temporary = self._repo()
        try:
            fixture.create_release_branch(
                repo,
                "release/v0.3.1",
                merged_into_default=False,
                dirty_worktree=True,
                push_default=True,
            )
            result = fixture.run_cleanup(repo, "v0.3.2")
            self.assertNotEqual(result.returncode, 0)
            branches = fixture._git_run(repo, "branch", "--list", "release/v0.3.1").stdout
            self.assertIn("release/v0.3.1", branches)
            self.assertEqual(
                fixture._git_run(repo, "branch", "--show-current").stdout.strip(),
                "release/v0.3.1",
            )
            self.assertTrue(fixture._git_run(repo, "status", "--porcelain").stdout)
        finally:
            temporary.cleanup()
