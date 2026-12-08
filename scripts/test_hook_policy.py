#!/usr/bin/env python3
import subprocess
import tempfile
import os
import unittest
import shutil
from pathlib import Path


def run(command: list[str], cwd: Path, input_text: str | None = None, env: dict[str, str] | None = None) -> subprocess.CompletedProcess[str]:
    current_env = os.environ.copy()
    current_env.pop("KUC_GUARDRAILS_SCOPE", None)
    if env:
        current_env.update(env)

    return subprocess.run(
        command,
        cwd=cwd,
        input=input_text,
        text=True,
        check=False,
        capture_output=True,
        env=current_env,
    )


def git(*args: str, cwd: Path, input_text: str | None = None, env: dict[str, str] | None = None) -> subprocess.CompletedProcess[str]:
    return run(["git", *args], cwd=cwd, input_text=input_text, env=env)


def write_text(path: Path, source: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(source, encoding="utf-8")


SOURCE_ROOT = Path(__file__).resolve().parents[1]


def install_hooks(repo: Path, evidence: str = "") -> dict[str, str]:
    shutil.copytree(SOURCE_ROOT / ".githooks", repo / ".githooks")
    shutil.copytree(SOURCE_ROOT / "scripts" / "hooks", repo / "scripts" / "hooks")
    for path in (repo / ".githooks").iterdir():
        path.chmod(0o755)
    for path in (repo / "scripts" / "hooks").iterdir():
        path.chmod(0o755)
    bin_dir = repo / "test-bin"
    bin_dir.mkdir()
    write_text(
        bin_dir / "gh",
        "#!/usr/bin/env bash\nprintf '%s\\n' \"${FAKE_ISSUE_EVIDENCE:-}\"\n",
    )
    (bin_dir / "gh").chmod(0o755)
    write_text(bin_dir / "just", "#!/usr/bin/env bash\nexit 0\n")
    (bin_dir / "just").chmod(0o755)
    return {
        "PATH": f"{bin_dir}:{os.environ['PATH']}",
        "FAKE_ISSUE_EVIDENCE": evidence,
    }


def prepare_scoped_hook_repo(repo: Path, branch: str, origin: str) -> tuple[dict[str, str], Path, str]:
    git("init", "-b", "master", cwd=repo)
    git("config", "user.name", "ci", cwd=repo)
    git("config", "user.email", "ci@example.com", cwd=repo)
    write_text(repo / "README.md", "base\n")
    write_text(repo / "ci" / "local-verification.json", "{}\n")
    git("add", ".", cwd=repo)
    git("commit", "-m", "initial commit", cwd=repo)
    base = git("rev-parse", "HEAD", cwd=repo).stdout.strip()
    git("remote", "add", "origin", origin, cwd=repo)
    git("update-ref", "refs/remotes/origin/master", base, cwd=repo)
    git("symbolic-ref", "refs/remotes/origin/HEAD", "refs/remotes/origin/master", cwd=repo)
    git("checkout", "-b", branch, cwd=repo)
    env = install_hooks(repo)
    write_text(repo / ".git" / "info" / "exclude", "test-bin/\nhook-scope\n")
    release = repo / "scripts" / "release"
    release.mkdir()
    shutil.copy(SOURCE_ROOT / "scripts" / "release" / "validation_scope.py", release)
    shutil.copy(SOURCE_ROOT / "scripts" / "release" / "check-scoped-validation.py", release)
    write_text(
        release / "verification_state.py",
        "import os\n"
        "from pathlib import Path\n"
        "RECEIPT_RELATIVE = Path('ci/local-verification.json')\n"
        "APPROVED_PIPELINE = ('local-verification-pipeline', ('rtk', 'proxy', 'just', 'local-verification-pipeline'))\n"
        "def tracked_input_manifest(repo):\n"
        "    return {}\n"
        "def refreshed_receipt_matches_full_gate(payload, manifest):\n"
        "    return os.environ.get('FAKE_STAGED_RECEIPT') == 'accepted'\n"
        "def context_matches(context, repo, require_context=True):\n"
        "    return os.environ.get('FAKE_CONTEXT', 'accepted') == 'accepted'\n"
        "def verify_local_receipt(repo, receipt, require_context=True):\n"
        "    mode = os.environ.get('FAKE_RECEIPT_MODE', 'failed')\n"
        "    return {'accepted': mode == 'accepted' and os.environ.get('FAKE_CONTEXT', 'accepted') == 'accepted', 'receipt_head_matches_checkout': False}\n"
        "def local_accepted(flags, require_context=True):\n"
        "    return flags['accepted']\n",
    )
    marker = repo / "hook-scope"
    write_text(
        repo / "test-bin" / "just",
        "#!/usr/bin/env bash\nif [[ \"${1:-}\" == --version ]]; then echo 'just 1.0.0'; exit 0; fi\nprintf '%s:%s\\n' \"${KUC_GUARDRAILS_SCOPE:-full}\" \"$*\" >> \"$HOOK_SCOPE_LOG\"\n",
    )
    system_git = shutil.which("git")
    assert system_git is not None
    write_text(
        repo / "test-bin" / "git",
        "#!/usr/bin/env bash\n"
        "if [[ \"$1\" == \"ls-remote\" ]]; then\n"
        "  printf '%s\\trefs/heads/master\\n' \"$FAKE_ORIGIN_MASTER\"\n"
        "  exit 0\n"
        "fi\n"
        f"exec {system_git} \"$@\"\n",
    )
    write_text(repo / "scripts" / "release" / "check-scoped-validation.py", "#!/usr/bin/env python3\nimport os\nimport sys\nfrom pathlib import Path\nPath(os.environ['HOOK_SCOPE_LOG']).write_text(sys.argv[1] + '\\n', encoding='utf-8')\n")
    (repo / "test-bin" / "just").chmod(0o755)
    (repo / "test-bin" / "git").chmod(0o755)
    git("add", ".githooks", "scripts", cwd=repo)
    git("commit", "-m", "hook fixture", cwd=repo)
    base = git("rev-parse", "HEAD", cwd=repo).stdout.strip()
    git("update-ref", "refs/remotes/origin/master", base, cwd=repo)
    return {**env, "HOOK_SCOPE_LOG": str(marker), "FAKE_ORIGIN_MASTER": base}, marker, base


class KucHookPolicyTest(unittest.TestCase):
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


if __name__ == "__main__":
    unittest.main()
