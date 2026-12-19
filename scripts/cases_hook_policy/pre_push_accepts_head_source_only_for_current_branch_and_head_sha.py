import tempfile
from pathlib import Path
from .run import git, prepare_scoped_hook_repo, run, write_text


class PrePushAcceptsHeadSourceOnlyForCurrentBranchAndHeadShaMethods:
    def test_pre_push_accepts_head_source_only_for_current_branch_and_head_sha(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            repo = Path(tmp) / "repo"
            repo.mkdir()
            env, marker, base = prepare_scoped_hook_repo(repo, "release/recovery-hook-scope", "https://github.com/HiroyukiFuruno/katana-ui-core.git")
            scope_path = repo / "scripts" / "release" / "validation_scope.py"
            write_text(scope_path, scope_path.read_text(encoding="utf-8") + "\n# committed\n")
            git("add", "scripts/release/validation_scope.py", cwd=repo)
            git("commit", "-m", "recovery hook #191", cwd=repo)
            head = git("rev-parse", "HEAD", cwd=repo).stdout.strip()

            result = run(
                [str(repo / ".githooks" / "pre-push"), "origin"],
                cwd=repo,
                input_text=f"HEAD {head} refs/heads/release/recovery-hook-scope {base}\n",
                env={**env, "KUC_PUSH_CONFIRMED": "1"},
            )

            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertEqual(marker.read_text(encoding="utf-8"), "--base\n")

    def test_pre_push_head_source_keeps_ref_sha_and_clean_tree_guards(self) -> None:
        cases = ("wrong-remote-ref", "wrong-local-sha", "dirty-tree")
        for case in cases:
            with self.subTest(case=case), tempfile.TemporaryDirectory() as tmp:
                repo = Path(tmp) / "repo"
                repo.mkdir()
                env, marker, base = prepare_scoped_hook_repo(repo, "release/recovery-hook-scope", "https://github.com/HiroyukiFuruno/katana-ui-core.git")
                scope_path = repo / "scripts" / "release" / "validation_scope.py"
                write_text(scope_path, scope_path.read_text(encoding="utf-8") + "\n# committed\n")
                git("add", "scripts/release/validation_scope.py", cwd=repo)
                git("commit", "-m", "recovery hook #191", cwd=repo)
                head = git("rev-parse", "HEAD", cwd=repo).stdout.strip()
                local_sha = base if case == "wrong-local-sha" else head
                remote_ref = "refs/heads/other" if case == "wrong-remote-ref" else "refs/heads/release/recovery-hook-scope"
                if case == "dirty-tree":
                    write_text(repo / "README.md", "dirty\n")

                result = run(
                    [str(repo / ".githooks" / "pre-push"), "origin"],
                    cwd=repo,
                    input_text=f"HEAD {local_sha} {remote_ref} {base}\n",
                    env={**env, "KUC_PUSH_CONFIRMED": "1"},
                )

                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                self.assertEqual(marker.read_text(encoding="utf-8"), "full:kuc-guardrails\n")

    def test_pre_push_head_source_reuses_only_accepted_receipt(self) -> None:
        for mode, dirty, context in (("accepted", False, "accepted"), ("accepted", False, "mismatch"), ("failed", False, "accepted"), ("accepted", True, "accepted")):
            with self.subTest(mode=mode, dirty=dirty, context=context), tempfile.TemporaryDirectory() as tmp:
                repo = Path(tmp) / "repo"
                repo.mkdir()
                env, marker, base = prepare_scoped_hook_repo(repo, "release/v0.7.1", "https://github.com/HiroyukiFuruno/katana-ui-core.git")
                write_text(repo / "src" / "product.rs", "pub fn changed() {}\n")
                git("add", "src/product.rs", cwd=repo)
                git("commit", "-m", "product change #191", cwd=repo)
                head = git("rev-parse", "HEAD", cwd=repo).stdout.strip()
                if dirty:
                    write_text(repo / "README.md", "dirty\n")

                result = run(
                    [str(repo / ".githooks" / "pre-push"), "origin"],
                    cwd=repo,
                    input_text=f"HEAD {head} refs/heads/release/v0.7.1 {base}\n",
                    env={**env, "KUC_PUSH_CONFIRMED": "1", "FAKE_RECEIPT_MODE": mode, "FAKE_CONTEXT": context},
                )

                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                if mode == "accepted" and context == "accepted" and not dirty:
                    self.assertFalse(marker.exists())
                else:
                    self.assertEqual(marker.read_text(encoding="utf-8"), "full:kuc-guardrails\n")

    def test_pre_push_mismatched_update_dirty_tree_or_stale_master_uses_full_gate(self) -> None:
        cases = ("mismatched-update", "dirty-tree", "stale-master")
        for case in cases:
            with self.subTest(case=case), tempfile.TemporaryDirectory() as tmp:
                repo = Path(tmp) / "repo"
                repo.mkdir()
                env, marker, base = prepare_scoped_hook_repo(repo, "release/recovery-hook-scope", "https://github.com/HiroyukiFuruno/katana-ui-core.git")
                scope_path = repo / "scripts" / "release" / "validation_scope.py"
                write_text(scope_path, scope_path.read_text(encoding="utf-8") + "\n# committed\n")
                git("add", "scripts/release/validation_scope.py", cwd=repo)
                git("commit", "-m", "recovery hook #166", cwd=repo)
                head = git("rev-parse", "HEAD", cwd=repo).stdout.strip()
                update_head = base if case == "mismatched-update" else head
                if case == "dirty-tree":
                    write_text(repo / "README.md", "dirty\n")
                if case == "stale-master":
                    env = {**env, "FAKE_ORIGIN_MASTER": head}
                result = run(
                    [str(repo / ".githooks" / "pre-push"), "origin"],
                    cwd=repo,
                    input_text=f"refs/heads/release/recovery-hook-scope {update_head} refs/heads/release/recovery-hook-scope {base}\n",
                    env={**env, "KUC_PUSH_CONFIRMED": "1"},
                )
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                self.assertEqual(marker.read_text(encoding="utf-8"), "full:kuc-guardrails\n")

    def test_pre_push_release_product_reuses_receipt_only_amend_and_rejects_source_change(self) -> None:
        for mode, expected_full in (("accepted", False), ("context-mismatch", True), ("failed", True), ("source-changed", True)):
            with self.subTest(mode=mode), tempfile.TemporaryDirectory() as tmp:
                repo = Path(tmp) / "repo"
                repo.mkdir()
                env, marker, base = prepare_scoped_hook_repo(repo, "release/v0.7.1", "https://github.com/HiroyukiFuruno/katana-ui-core.git")
                write_text(repo / "src" / "product.rs", "pub fn changed() {}\n")
                git("add", "src/product.rs", cwd=repo)
                git("commit", "-m", "product change #166", cwd=repo)
                head = git("rev-parse", "HEAD", cwd=repo).stdout.strip()
                result = run(
                    [str(repo / ".githooks" / "pre-push"), "origin"],
                    cwd=repo,
                    input_text=f"refs/heads/release/v0.7.1 {head} refs/heads/release/v0.7.1 {base}\n",
                    env={**env, "KUC_PUSH_CONFIRMED": "1", "FAKE_RECEIPT_MODE": "accepted" if mode == "context-mismatch" else mode, "FAKE_CONTEXT": "mismatch" if mode == "context-mismatch" else "accepted"},
                )
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                if expected_full:
                    self.assertEqual(marker.read_text(encoding="utf-8"), "full:kuc-guardrails\n")
                else:
                    self.assertFalse(marker.exists())
