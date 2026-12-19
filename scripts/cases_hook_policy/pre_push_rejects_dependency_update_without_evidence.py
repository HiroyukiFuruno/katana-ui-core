import tempfile
from pathlib import Path
from .run import git, install_hooks, run, write_text


class PrePushRejectsDependencyUpdateWithoutEvidenceMethods:
    def test_pre_push_rejects_dependency_update_without_evidence(self) -> None:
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

            write_text(repo / "Cargo.toml", "[workspace]\n")
            git("add", "Cargo.toml", cwd=repo)
            git("commit", "-m", "#21 initial release", cwd=repo)
            git("checkout", "-b", "feature/push", cwd=repo)
            env = install_hooks(repo)

            write_text(repo / "Cargo.lock", "version = 4\n[[package]]\nname = 'serde'\nversion = '1.0.0'\nsource = 'registry+https://example.test'\n")
            git("add", "Cargo.lock", cwd=repo)
            git("commit", "-m", "update lock file", cwd=repo)

            commit_sha = git("rev-parse", "HEAD", cwd=repo).stdout.strip()
            parent = git("rev-parse", "HEAD~1", cwd=repo).stdout.strip()
            git("update-ref", "refs/remotes/origin/master", parent, cwd=repo)
            push_line = f"refs/heads/feature/push {commit_sha} refs/heads/master {parent}\n"
            self.assertEqual(run(["bash", "-c", "cat"], cwd=repo, input_text=push_line).stdout, push_line)

            result = run(
                [str(repo / ".githooks" / "pre-push"), "origin", "https://github.com/example/repo.git"],
                cwd=repo,
                input_text=push_line,
                env={**env, "KUC_PUSH_CONFIRMED": "1", "KUC_HOOK_TRACE": "1"},
            )
            self.assertNotEqual(
                result.returncode,
                0,
                result.stdout
                + result.stderr
                + git("show", "--stat", "--oneline", "HEAD", cwd=repo).stdout,
            )

            git("commit", "--amend", "-m", "feat: update lock file #21", cwd=repo)
            commit_sha = git("rev-parse", "HEAD", cwd=repo).stdout.strip()
            parent = git("rev-parse", "HEAD~1", cwd=repo).stdout.strip()

            result_ok = run(
                [str(repo / ".githooks" / "pre-push"), "origin", "https://github.com/example/repo.git"],
                cwd=repo,
                input_text=f"refs/heads/feature/push {commit_sha} refs/heads/master {parent}\n",
                env={**env, "KUC_PUSH_CONFIRMED": "1", "FAKE_ISSUE_EVIDENCE": "upstream published version API migration manifest lock verification"},
            )
            self.assertEqual(result_ok.returncode, 0, result_ok.stdout + result_ok.stderr)

    def test_pre_push_ignores_dependency_commit_already_reachable_from_origin_master(self) -> None:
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
            remote_branch_tip = git("rev-parse", "HEAD", cwd=repo).stdout.strip()

            write_text(repo / "Cargo.lock", "version = 4\n[[package]]\nname = 'serde'\nversion = '1.1.0'\nsource = 'registry+https://example.test'\n")
            git("add", "Cargo.lock", cwd=repo)
            git("commit", "-m", "update lock file", cwd=repo)
            published_dependency_commit = git("rev-parse", "HEAD", cwd=repo).stdout.strip()
            git("update-ref", "refs/remotes/origin/master", published_dependency_commit, cwd=repo)
            git("update-ref", "refs/remotes/origin/feature/rebased", remote_branch_tip, cwd=repo)

            git("switch", "-c", "feature/rebased", cwd=repo)
            env = install_hooks(repo)
            write_text(repo / "README.md", "rebased follow-up\n")
            git("add", "README.md", cwd=repo)
            git("commit", "-m", "docs: rebase follow-up #165", cwd=repo)
            local_tip = git("rev-parse", "HEAD", cwd=repo).stdout.strip()

            result = run(
                [str(repo / ".githooks" / "pre-push"), "origin", "https://github.com/example/repo.git"],
                cwd=repo,
                input_text=(
                    f"refs/heads/feature/rebased {local_tip} "
                    f"refs/heads/feature/rebased {remote_branch_tip}\n"
                ),
                env={**env, "KUC_PUSH_CONFIRMED": "1", "KUC_HOOK_TRACE": "1"},
            )

            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertNotIn(published_dependency_commit, result.stderr)

    def test_first_push_checks_all_commits_not_present_on_remote(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            repo = Path(tmp) / "repo"
            repo.mkdir()
            git("init", "-b", "master", cwd=repo)
            git("config", "user.name", "ci", cwd=repo)
            git("config", "user.email", "ci@example.com", cwd=repo)
            write_text(repo / "README.md", "initial\n")
            git("add", "README.md", cwd=repo)
            git("commit", "-m", "initial commit", cwd=repo)
            remote_base = git("rev-parse", "HEAD", cwd=repo).stdout.strip()
            git("update-ref", "refs/remotes/origin/master", remote_base, cwd=repo)

            git("checkout", "-b", "feature/first-push", cwd=repo)
            env = install_hooks(repo)
            write_text(repo / "Cargo.lock", "version = 4\n[[package]]\nname = 'serde'\nversion = '1.0.0'\nsource = 'registry+https://example.test'\n")
            git("add", "Cargo.lock", cwd=repo)
            git("commit", "-m", "update lock file", cwd=repo)
            dependency_commit = git("rev-parse", "HEAD", cwd=repo).stdout.strip()

            write_text(repo / "README.md", "initial\nfollow-up\n")
            git("add", "README.md", cwd=repo)
            git("commit", "-m", "docs: follow up #21", cwd=repo)
            tip = git("rev-parse", "HEAD", cwd=repo).stdout.strip()
            zero = "0" * 40

            result = run(
                [str(repo / ".githooks" / "pre-push"), "origin", "https://github.com/example/repo.git"],
                cwd=repo,
                input_text=f"refs/heads/feature/first-push {tip} refs/heads/feature/first-push {zero}\n",
                env={**env, "KUC_PUSH_CONFIRMED": "1", "KUC_HOOK_TRACE": "1"},
            )

            self.assertNotEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertIn(dependency_commit, result.stderr)
            self.assertIn(
                "downstream dependency updates on pushed commits need repository issue reference",
                result.stderr,
            )
