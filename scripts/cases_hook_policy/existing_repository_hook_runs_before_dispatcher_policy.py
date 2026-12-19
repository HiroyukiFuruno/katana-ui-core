import tempfile
from pathlib import Path
from .run import git, install_hooks, run, write_text


class ExistingRepositoryHookRunsBeforeDispatcherPolicyMethods:
    def test_temporary_index_rejects_long_file_even_when_worktree_is_short(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            repo = Path(tmp)
            git("init", "-q", cwd=repo)
            env = install_hooks(repo)
            env["GIT_INDEX_FILE"] = str(repo / ".git" / "partial-index")
            write_text(repo / "part.rs", "x\n" * 201)
            staged = git("add", "part.rs", cwd=repo, env=env)
            self.assertEqual(staged.returncode, 0, staged.stderr)
            write_text(repo / "part.rs", "x\n")
            result = run([str(repo / ".githooks" / "pre-commit")], cwd=repo, env=env)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("part.rs: 201 lines", result.stderr)

    def test_existing_repository_hook_runs_before_dispatcher_policy(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            repo = Path(tmp) / "repo"
            repo.mkdir()
            git("init", "-b", "master", cwd=repo)
            env = install_hooks(repo)
            order = repo / "hook-order"
            write_text(
                repo / "test-bin" / "just",
                "#!/usr/bin/env bash\nprintf 'repository\\n' >> \"$HOOK_ORDER_LOG\"\n",
            )
            (repo / "test-bin" / "just").chmod(0o755)
            write_text(
                repo / "scripts" / "hooks" / "kuc-hook-dispatcher.sh",
                "#!/usr/bin/env bash\nprintf 'dispatcher\\n' >> \"$HOOK_ORDER_LOG\"\n",
            )
            (repo / "scripts" / "hooks" / "kuc-hook-dispatcher.sh").chmod(0o755)

            result = run(
                [str(repo / ".githooks" / "pre-commit")],
                cwd=repo,
                env={**env, "HOOK_ORDER_LOG": str(order)},
            )
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertEqual(order.read_text(encoding="utf-8").splitlines(), ["repository", "dispatcher"])

    def test_commit_msg_requires_issue_reference_on_non_default_branch(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            repo = root / "repo"
            repo.mkdir()
            git("init", "-b", "master", cwd=repo)
            git("config", "user.name", "ci", cwd=repo)
            git("config", "user.email", "ci@example.com", cwd=repo)
            write_text(repo / "README.md", "a")
            git("add", "README.md", cwd=repo)
            git("commit", "-m", "initial commit", cwd=repo)

            git("checkout", "-b", "feature/test", cwd=repo)
            env = install_hooks(repo)
            message = repo / ".git" / "COMMIT_EDITMSG"
            message.write_text("update docs", encoding="utf-8")

            result = run(
                [str(repo / ".githooks" / "commit-msg"), str(message)],
                cwd=repo,
                input_text=None,
                env=env,
            )

            self.assertNotEqual(
                result.returncode,
                0,
                result.stdout
                + result.stderr
                + git("show", "--stat", "--oneline", "HEAD", cwd=repo).stdout,
            )

            write_text(message, "feat: add docs #12",)
            result_ok = run(
                [str(repo / ".githooks" / "commit-msg"), str(message)],
                cwd=repo,
                env=env,
            )
            self.assertEqual(result_ok.returncode, 0, result_ok.stdout + result_ok.stderr)

    def test_commit_msg_requires_dependency_evidence(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            repo = root / "repo"
            repo.mkdir()
            git("init", "-b", "master", cwd=repo)
            git("config", "user.name", "ci", cwd=repo)
            git("config", "user.email", "ci@example.com", cwd=repo)

            write_text(repo / "Cargo.toml", "[workspace]\n[workspace.dependencies]\nserde = '1.0'\n")
            git("add", "Cargo.toml", cwd=repo)
            git("commit", "-m", "initial commit", cwd=repo)
            git("checkout", "-b", "feature/deps", cwd=repo)
            evidence = "upstream published version API migration manifest lock verification"
            env = install_hooks(repo, evidence)

            write_text(repo / "Cargo.toml", "[workspace]\n[workspace.dependencies]\nserde = '1.0'\n")
            git("add", "Cargo.toml", cwd=repo)
            msg = repo / "tmpmsg"
            msg.write_text("feat: bump dependency", encoding="utf-8")

            result = run(
                [str(repo / ".githooks" / "commit-msg"), str(msg)],
                cwd=repo,
                env=env,
            )
            self.assertNotEqual(result.returncode, 0)

            msg.write_text(
                "feat: bump dependency for #21",
                encoding="utf-8",
            )
            result_ok = run(
                [str(repo / ".githooks" / "commit-msg"), str(msg)],
                cwd=repo,
                env=env,
            )
            self.assertEqual(result_ok.returncode, 0, result_ok.stdout + result_ok.stderr)

    def test_commit_msg_allows_workspace_version_and_lock_changes_without_dependency_evidence(self) -> None:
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
            git("checkout", "-b", "feature/version", cwd=repo)
            env = install_hooks(repo)
            write_text(repo / "Cargo.toml", "[workspace]\nmembers = ['crates/katana-ui-core']\n[workspace.package]\nversion = '0.1.1'\n")
            write_text(repo / "Cargo.lock", "version = 4\n[[package]]\nname = 'katana-ui-core'\nversion = '0.1.1'\n")
            git("add", "Cargo.toml", "Cargo.lock", cwd=repo)
            message = repo / "tmpmsg"
            message.write_text("release: v0.1.1 #165", encoding="utf-8")

            result = run([str(repo / ".githooks" / "commit-msg"), str(message)], cwd=repo, env=env)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
