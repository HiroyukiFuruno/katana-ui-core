from __future__ import annotations
import subprocess
from pathlib import Path
import os
import sys


class ReleaseCleanupFixture:
    def __init__(self, tmpdir: Path) -> None:
        self.tmpdir = tmpdir
        self.remote = self.tmpdir / "remote.git"
        self.source = self.tmpdir / "source"
        self.fake_bin = self.tmpdir / "fake-bin"
        self.fake_bin.mkdir()
        local_env = subprocess.run(
            ["git", "rev-parse", "--local-env-vars"],
            cwd=self.tmpdir,
            check=True,
            text=True,
            capture_output=True,
        ).stdout.split()
        self._git_local_env = tuple(local_env)
        self._configure_fake_gh()

    def _git_env(self) -> dict[str, str]:
        env = os.environ.copy()
        for name in self._git_local_env:
            env.pop(name, None)
        return env

    def _run(self, cwd: Path, *args: str) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            [*args],
            cwd=cwd,
            env=self._git_env(),
            check=True,
            text=True,
            capture_output=True,
        )

    def _git_run(
        self, cwd: Path, *args: str, check: bool = True
    ) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            ["git", *args],
            cwd=cwd,
            env=self._git_env(),
            check=check,
            text=True,
            capture_output=True,
        )

    def _configure_fake_gh(self) -> None:
        script = self.fake_bin / "gh"
        script.write_text(
            "#!/usr/bin/env sh\n"
            'if [ "$1" = "release" ] && [ "$2" = "view" ]; then\n'
            "  exit 0\n"
            "fi\n"
            'if [ "$1" = "pr" ] && [ "$2" = "list" ]; then\n'
            '  if [ "${FAKE_GH_PR_LIST_FAIL:-0}" = "1" ]; then exit 1; fi\n'
            '  case " $* " in\n'
            '    *"--head ${FAKE_GH_MERGED_HEAD:-__none__} "*) printf \'[{"number":1,"mergedAt":"2026-08-31T00:00:00Z","baseRefName":"master","headRefOid":"%s"}]\\n\' "${FAKE_GH_MERGED_OID:-stale}" ;;\n'
            '    *) printf \'[]\\n\' ;;\n'
            "  esac\n"
            "  exit 0\n"
            "fi\n"
            "exit 1\n",
            encoding="utf-8",
        )
        os.chmod(script, 0o755)

    def _write(self, path: Path, text: str) -> None:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")

    def _configure_git(self, repo: Path) -> None:
        self._run(repo, "git", "config", "user.name", "Test Runner")
        self._run(repo, "git", "config", "user.email", "test@example.com")

    def setup_repository(self) -> Path:
        self._run(self.tmpdir, "git", "init", str(self.source))
        self._configure_git(self.source)
        self._write(self.source / "README.md", "base\n")
        self._run(self.source, "git", "add", "README.md")
        self._run(self.source, "git", "commit", "-m", "initial commit")
        self._run(self.tmpdir, "git", "init", "--bare", str(self.remote))
        self._run(self.source, "git", "remote", "add", "origin", str(self.remote))
        self._run(self.source, "git", "push", "-u", "origin", "master")

        local = self.tmpdir / "local"
        self._run(self.tmpdir, "git", "clone", str(self.remote), str(local))
        self._configure_git(local)
        self._run(local, "git", "remote", "set-head", "origin", "-a")
        return local

    def create_release_branch(
        self,
        repo: Path,
        name: str,
        merged_into_default: bool,
        dirty_worktree: bool = False,
        push_default: bool = True,
    ) -> None:
        self._run(repo, "git", "switch", "-c", name, "master")
        self._write(repo / "CHANGELOG.md", f"{name}\n")
        self._run(repo, "git", "add", "CHANGELOG.md")
        self._run(repo, "git", "commit", "-m", f"{name} commit")

        if merged_into_default:
            self._run(repo, "git", "switch", "master")
            self._run(repo, "git", "merge", "--ff-only", name)
            if push_default:
                self._run(repo, "git", "push", "--force", "origin", "master")
        else:
            self._run(repo, "git", "switch", "master")

        self._run(repo, "git", "push", "--force", "-u", "origin", name)

        if dirty_worktree:
            self._run(repo, "git", "switch", name)
            self._write(repo / "CHANGELOG.md", f"{name} dirty\n")

    def create_squash_merged_release_branch(self, repo: Path, name: str) -> None:
        self._run(repo, "git", "switch", "-c", name, "master")
        self._write(repo / "CHANGELOG.md", f"{name}\n")
        self._run(repo, "git", "add", "CHANGELOG.md")
        self._run(repo, "git", "commit", "-m", f"{name} commit")
        self._run(repo, "git", "switch", "master")
        self._run(repo, "git", "merge", "--squash", name)
        self._run(repo, "git", "commit", "-m", f"squash merge {name}")
        self._run(repo, "git", "push", "--force", "origin", "master")
        self._run(repo, "git", "push", "--force", "-u", "origin", name)

    def run_cleanup(
        self, repo: Path, version: str, *, remote: bool = False
    ) -> subprocess.CompletedProcess[str]:
        env = self._git_env()
        env["GITHUB_REPOSITORY"] = "test-org/test-repo"
        env["PATH"] = f"{self.fake_bin}{os.pathsep}{env['PATH']}"
        script = Path(__file__).parent.parent.joinpath("release") / "cleanup-release-branches.py"
        command = [sys.executable, str(script), "--version", version]
        if remote:
            command.append("--remote")
        return subprocess.run(
            command,
            cwd=repo,
            text=True,
            env=env,
            capture_output=True,
        )

    def run_cleanup_with_env(
        self, repo: Path, version: str, *, remote: bool = False, **extra_env: str
    ) -> subprocess.CompletedProcess[str]:
        env = self._git_env()
        env.update(extra_env)
        for name in self._git_local_env:
            env.pop(name, None)
        env["GITHUB_REPOSITORY"] = "test-org/test-repo"
        env["PATH"] = f"{self.fake_bin}{os.pathsep}{env['PATH']}"
        script = Path(__file__).parent.parent.joinpath("release") / "cleanup-release-branches.py"
        command = [sys.executable, str(script), "--version", version]
        if remote:
            command.append("--remote")
        return subprocess.run(
            command,
            cwd=repo,
            text=True,
            env=env,
            capture_output=True,
        )
