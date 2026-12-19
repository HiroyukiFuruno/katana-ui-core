import tempfile
from pathlib import Path
from .run import git, prepare_scoped_hook_repo, run, write_text


class ReadmeOnlyNormalBranchUsesActualDocumentationHooksMethods:
    def test_readme_only_normal_branch_uses_actual_documentation_hooks(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            repo = Path(tmp) / "repo"
            repo.mkdir()
            branch = "docs/readme-link"
            env, marker, base = prepare_scoped_hook_repo(repo, branch, "https://github.com/HiroyukiFuruno/katana-ui-core.git")
            write_text(repo / "README.md", "# README\n[Website](https://example.org/)\n")
            git("add", "README.md", cwd=repo)
            result = run([str(repo / ".githooks" / "pre-commit")], cwd=repo, env=env)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertEqual(marker.read_text(), "documentation:kuc-guardrails\n")
            git("commit", "-m", "docs #123", cwd=repo)
            head = git("rev-parse", "HEAD", cwd=repo).stdout.strip()
            result = run([str(repo / ".githooks" / "pre-push"), "origin"], cwd=repo,
                         input_text=f"refs/heads/{branch} {head} refs/heads/{branch} {'0'*40}\n",
                         env={**env, "KUC_PUSH_CONFIRMED": "1"})
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertEqual(marker.read_text(), "--documentation\n")

    def test_pre_commit_scopes_canonical_release_ci_change(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            repo = Path(tmp) / "repo"
            repo.mkdir()
            env, marker, _ = prepare_scoped_hook_repo(repo, "release/ci-hook-scope", "https://github.com/HiroyukiFuruno/katana-ui-core.git")
            scope_path = repo / "scripts" / "release" / "validation_scope.py"
            write_text(scope_path, scope_path.read_text(encoding="utf-8") + "\n# staged\n")
            git("add", "scripts/release/validation_scope.py", cwd=repo)
            result = run([str(repo / ".githooks" / "pre-commit")], cwd=repo, env=env)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertEqual(marker.read_text(encoding="utf-8"), "automation:kuc-guardrails\n")

    def test_pre_commit_unstaged_tracked_change_uses_full_gate(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            repo = Path(tmp) / "repo"
            repo.mkdir()
            env, marker, _ = prepare_scoped_hook_repo(repo, "release/ci-hook-scope", "https://github.com/HiroyukiFuruno/katana-ui-core.git")
            scope_path = repo / "scripts" / "release" / "validation_scope.py"
            write_text(scope_path, scope_path.read_text(encoding="utf-8") + "\n# staged\n")
            git("add", "scripts/release/validation_scope.py", cwd=repo)
            write_text(repo / "README.md", "unstaged\n")
            result = run([str(repo / ".githooks" / "pre-commit")], cwd=repo, env=env)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertEqual(marker.read_text(encoding="utf-8"), "full:kuc-guardrails\n")

    def test_pre_commit_untracked_file_uses_full_gate(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            repo = Path(tmp) / "repo"
            repo.mkdir()
            env, marker, _ = prepare_scoped_hook_repo(repo, "release/ci-hook-scope", "https://github.com/HiroyukiFuruno/katana-ui-core.git")
            scope_path = repo / "scripts" / "release" / "validation_scope.py"
            write_text(scope_path, scope_path.read_text(encoding="utf-8") + "\n# staged\n")
            git("add", "scripts/release/validation_scope.py", cwd=repo)
            write_text(repo / "untracked-local-note", "must force full\n")
            result = run([str(repo / ".githooks" / "pre-commit")], cwd=repo, env=env)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertEqual(marker.read_text(encoding="utf-8"), "full:kuc-guardrails\n")

    def test_pre_commit_scopes_release_version_automation_and_documentation(self) -> None:
        cases = (
            ("scripts/release/validation_scope.py", "--staged"),
            ("README.md", "--documentation"),
        )
        for relative, expected in cases:
            with self.subTest(relative=relative), tempfile.TemporaryDirectory() as tmp:
                repo = Path(tmp) / "repo"
                repo.mkdir()
                env, marker, _ = prepare_scoped_hook_repo(repo, "release/v0.7.1", "https://github.com/HiroyukiFuruno/katana-ui-core.git")
                path = repo / relative
                write_text(path, path.read_text(encoding="utf-8") + "\n# staged\n")
                git("add", relative, cwd=repo)
                result = run([str(repo / ".githooks" / "pre-commit")], cwd=repo, env=env)
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                scope = "automation" if expected == "--staged" else "documentation"
                self.assertEqual(marker.read_text(encoding="utf-8"), f"{scope}:kuc-guardrails\n")

    def test_pre_commit_reuses_only_accepted_receipt_only_amend(self) -> None:
        for accepted, product_change, context in ((True, False, "accepted"), (True, False, "mismatch"), (False, False, "accepted"), (True, True, "accepted")):
            with self.subTest(accepted=accepted, product_change=product_change, context=context), tempfile.TemporaryDirectory() as tmp:
                repo = Path(tmp) / "repo"
                repo.mkdir()
                env, marker, _ = prepare_scoped_hook_repo(repo, "release/v0.7.1", "https://github.com/HiroyukiFuruno/katana-ui-core.git")
                payload = {"pipeline": [{"name": "local-verification-pipeline", "command": ["rtk", "proxy", "just", "local-verification-pipeline"], "exit_code": 0}], "local_context": {}}
                write_text(repo / "ci" / "local-verification.json", __import__("json").dumps(payload))
                git("add", "ci/local-verification.json", cwd=repo)
                if product_change:
                    write_text(repo / "src" / "product.rs", "pub fn changed() {}\n")
                    git("add", "src/product.rs", cwd=repo)
                result = run([str(repo / ".githooks" / "pre-commit")], cwd=repo, env={**env, "FAKE_STAGED_RECEIPT": "accepted" if accepted else "failed", "FAKE_CONTEXT": context})
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                if accepted and not product_change:
                    self.assertEqual(marker.read_text(encoding="utf-8"), "receipt:kuc-guardrails\n")
                else:
                    self.assertEqual(marker.read_text(encoding="utf-8"), "full:kuc-guardrails\n")

    def test_pre_commit_fork_branch_unknown_and_product_changes_use_full_gate(self) -> None:
        cases = (
            ("release/ci-hook-scope", "https://github.com/example/katana-ui-core.git", "scripts/release/validation_scope.py"),
            ("release/feature-hook-scope", "https://github.com/HiroyukiFuruno/katana-ui-core.git", "scripts/release/validation_scope.py"),
            ("release/ci-hook-scope", "https://github.com/HiroyukiFuruno/katana-ui-core.git", "docs/unknown.bin"),
            ("release/v0.7.1", "https://github.com/HiroyukiFuruno/katana-ui-core.git", "crates/core/src/lib.rs"),
        )
        for branch, origin, relative in cases:
            with self.subTest(branch=branch, origin=origin, relative=relative), tempfile.TemporaryDirectory() as tmp:
                repo = Path(tmp) / "repo"
                repo.mkdir()
                env, marker, _ = prepare_scoped_hook_repo(repo, branch, origin)
                write_text(repo / relative, "changed\n")
                git("add", relative, cwd=repo)
                result = run([str(repo / ".githooks" / "pre-commit")], cwd=repo, env=env)
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                self.assertEqual(marker.read_text(encoding="utf-8"), "full:kuc-guardrails\n")

    def test_pre_push_scopes_canonical_release_recovery_range(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            repo = Path(tmp) / "repo"
            repo.mkdir()
            env, marker, base = prepare_scoped_hook_repo(repo, "release/recovery-hook-scope", "https://github.com/HiroyukiFuruno/katana-ui-core.git")
            scope_path = repo / "scripts" / "release" / "validation_scope.py"
            write_text(scope_path, scope_path.read_text(encoding="utf-8") + "\n# committed\n")
            git("add", "scripts/release/validation_scope.py", cwd=repo)
            git("commit", "-m", "recovery hook #166", cwd=repo)
            head = git("rev-parse", "HEAD", cwd=repo).stdout.strip()
            result = run(
                [str(repo / ".githooks" / "pre-push"), "origin"],
                cwd=repo,
                input_text=f"refs/heads/release/recovery-hook-scope {head} refs/heads/release/recovery-hook-scope {base}\n",
                env={**env, "KUC_PUSH_CONFIRMED": "1"},
            )
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertEqual(marker.read_text(encoding="utf-8"), "--base\n")
