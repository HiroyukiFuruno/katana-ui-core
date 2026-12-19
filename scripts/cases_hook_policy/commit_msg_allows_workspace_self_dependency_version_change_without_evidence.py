import tempfile
from pathlib import Path
from .run import git, install_hooks, run, write_text


class CommitMsgAllowsWorkspaceSelfDependencyVersionChangeWithoutEvidenceMethods:
    def test_commit_msg_allows_workspace_self_dependency_version_change_without_evidence(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            repo = Path(tmp) / "repo"
            repo.mkdir()
            git("init", "-b", "master", cwd=repo)
            git("config", "user.name", "ci", cwd=repo)
            git("config", "user.email", "ci@example.com", cwd=repo)
            write_text(repo / "Cargo.toml", "[workspace]\nmembers = ['crates/katana-ui-core']\n[workspace.dependencies]\nkatana-ui-core = '0.1.0'\n")
            write_text(repo / "crates" / "katana-ui-core" / "Cargo.toml", "[package]\nname = 'katana-ui-core'\nversion = '0.1.0'\n")
            git("add", "Cargo.toml", "crates/katana-ui-core/Cargo.toml", cwd=repo)
            git("commit", "-m", "initial commit", cwd=repo)
            git("checkout", "-b", "feature/version", cwd=repo)
            env = install_hooks(repo)
            write_text(repo / "Cargo.toml", "[workspace]\nmembers = ['crates/katana-ui-core']\n[workspace.dependencies]\nkatana-ui-core = '0.1.1'\n")
            git("add", "Cargo.toml", cwd=repo)
            message = repo / "tmpmsg"
            message.write_text("release: v0.1.1 #165", encoding="utf-8")

            result = run([str(repo / ".githooks" / "commit-msg"), str(message)], cwd=repo, env=env)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_commit_msg_treats_malformed_cargo_manifest_as_dependency_change(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            repo = Path(tmp) / "repo"
            repo.mkdir()
            git("init", "-b", "master", cwd=repo)
            git("config", "user.name", "ci", cwd=repo)
            git("config", "user.email", "ci@example.com", cwd=repo)
            write_text(repo / "Cargo.toml", "[workspace]\n")
            git("add", "Cargo.toml", cwd=repo)
            git("commit", "-m", "initial commit", cwd=repo)
            git("checkout", "-b", "feature/deps", cwd=repo)
            env = install_hooks(repo)
            write_text(repo / "Cargo.toml", "[workspace\n")
            git("add", "Cargo.toml", cwd=repo)
            message = repo / "tmpmsg"
            message.write_text("chore: invalid manifest #21", encoding="utf-8")

            result = run([str(repo / ".githooks" / "commit-msg"), str(message)], cwd=repo, env=env)
            self.assertNotEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_commit_msg_treats_malformed_cargo_lock_as_dependency_change(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            repo = Path(tmp) / "repo"
            repo.mkdir()
            git("init", "-b", "master", cwd=repo)
            git("config", "user.name", "ci", cwd=repo)
            git("config", "user.email", "ci@example.com", cwd=repo)
            write_text(repo / "Cargo.toml", "[workspace]\n")
            write_text(repo / "Cargo.lock", "version = 4\n")
            git("add", "Cargo.toml", "Cargo.lock", cwd=repo)
            git("commit", "-m", "initial commit", cwd=repo)
            git("checkout", "-b", "feature/deps", cwd=repo)
            env = install_hooks(repo)
            write_text(repo / "Cargo.lock", "[[package\n")
            git("add", "Cargo.lock", cwd=repo)
            message = repo / "tmpmsg"
            message.write_text("chore: invalid lock #21", encoding="utf-8")

            result = run([str(repo / ".githooks" / "commit-msg"), str(message)], cwd=repo, env=env)
            self.assertNotEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_commit_msg_requires_evidence_for_external_lock_package_update(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            repo = Path(tmp) / "repo"
            repo.mkdir()
            git("init", "-b", "master", cwd=repo)
            git("config", "user.name", "ci", cwd=repo)
            git("config", "user.email", "ci@example.com", cwd=repo)
            write_text(repo / "Cargo.toml", "[workspace]\n")
            write_text(repo / "Cargo.lock", "version = 4\n[[package]]\nname = 'serde'\nversion = '1.0.0'\nsource = 'registry+https://example.test'\n")
            git("add", "Cargo.toml", "Cargo.lock", cwd=repo)
            git("commit", "-m", "initial commit", cwd=repo)
            git("checkout", "-b", "feature/deps", cwd=repo)
            env = install_hooks(repo)
            write_text(repo / "Cargo.lock", "version = 4\n[[package]]\nname = 'serde'\nversion = '1.1.0'\nsource = 'registry+https://example.test'\n")
            git("add", "Cargo.lock", cwd=repo)
            message = repo / "tmpmsg"
            message.write_text("deps: update serde #21", encoding="utf-8")

            result = run([str(repo / ".githooks" / "commit-msg"), str(message)], cwd=repo, env=env)
            self.assertNotEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_pre_push_allows_workspace_version_and_lock_changes_without_dependency_evidence(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            repo = Path(tmp) / "repo"
            repo.mkdir()
            git("init", "-b", "master", cwd=repo)
            git("config", "user.name", "ci", cwd=repo)
            git("config", "user.email", "ci@example.com", cwd=repo)
            write_text(repo / "Cargo.toml", "[workspace]\nmembers = ['crates/katana-ui-core']\n[workspace.package]\nversion = '0.1.0'\n")
            write_text(repo / "crates" / "katana-ui-core" / "Cargo.toml", "[package]\nname = 'katana-ui-core'\nversion.workspace = true\n")
            write_text(repo / "Cargo.lock", "version = 4\n[[package]]\nname = 'katana-ui-core'\nversion = '0.1.0'\n")
            git("add", "Cargo.toml", "Cargo.lock", "crates/katana-ui-core/Cargo.toml", cwd=repo)
            git("commit", "-m", "initial commit", cwd=repo)
            base = git("rev-parse", "HEAD", cwd=repo).stdout.strip()
            git("update-ref", "refs/remotes/origin/master", base, cwd=repo)
            git("checkout", "-b", "feature/version", cwd=repo)
            env = install_hooks(repo)
            write_text(repo / "Cargo.toml", "[workspace]\nmembers = ['crates/katana-ui-core']\n[workspace.package]\nversion = '0.1.1'\n")
            write_text(repo / "Cargo.lock", "version = 4\n[[package]]\nname = 'katana-ui-core'\nversion = '0.1.1'\n")
            git("add", "Cargo.toml", "Cargo.lock", cwd=repo)
            git("commit", "-m", "release: v0.1.1 #165", cwd=repo)
            tip = git("rev-parse", "HEAD", cwd=repo).stdout.strip()

            result = run(
                [str(repo / ".githooks" / "pre-push"), "origin", "https://github.com/example/repo.git"],
                cwd=repo,
                input_text=f"refs/heads/feature/version {tip} refs/heads/master {base}\n",
                env={**env, "KUC_PUSH_CONFIRMED": "1"},
            )
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
