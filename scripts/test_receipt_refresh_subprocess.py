"""Isolated subprocess protocol test; this is not a product E2E test.

It executes the candidate CLIs in a disposable Git repository.  The product
pipeline and GitHub API are intentionally fixture-backed, while the receipt
producer, refresh command, full-gate verifier, and publication admission
script run as real child processes without Python mocks.
"""

from __future__ import annotations

import importlib.util
import json
from pathlib import Path
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch


ROOT = Path(__file__).resolve().parents[1]
REPOSITORY = "owner/repository"
PR_NUMBER = 17
CONFIGURATION_TESTS = (
    ("test_ci_head_reuse.py", ()),
    ("test_metadata_attestation.py", ()),
    ("test_strict_coverage_measure.py", ()),
    ("test_publication_admission.py", ()),
    ("test_scope_receipt.py", ()),
    ("test_pr_ci_full_gate.py", ()),
    ("test_coverage_ci_storage.py", ()),
    ("test_verify_reusable_release_evidence.py", ()),
    ("test_kuc_guardrails.py", ()),
    ("test_ci_verification_state.py", ()),
    ("assert-kuc-release-readiness.py", ("--self-test",)),
    ("assert-kuc-release-readiness.py", ()),
)
DOCUMENTATION_TESTS = (
    ("assert-kuc-guardrails.py", ()),
    ("assert-kuc-release-readiness.py", ()),
    ("assert-root-plan-task-drift.py", ()),
)
WORKFLOW_READERS_OUTSIDE_CONFIGURATION_PIPELINE = (
    "test_receipt_refresh.py",
    "test_receipt_refresh_subprocess.py",
    "test_split_gate_evidence.py",
)


def configuration_log(name: str, arguments: tuple[str, ...], python: Path) -> str:
    return f"{name}:{' '.join(arguments)}:{python}"


def initial_proof_log(fixture: "IsolatedProtocolRepository") -> list[str]:
    return ["pipeline", *documentation_logs(fixture, fixture.darwin_python)]


def documentation_logs(fixture: "IsolatedProtocolRepository", python: Path) -> list[str]:
    return [configuration_log(name, arguments, python) for name, arguments in DOCUMENTATION_TESTS]


def run(command: list[str], cwd: Path, environment: dict[str, str], expected: int = 0) -> subprocess.CompletedProcess[str]:
    result = subprocess.run(command, cwd=cwd, env=environment, capture_output=True, text=True, check=False)
    if result.returncode != expected:
        raise AssertionError(
            f"expected exit {expected}, got {result.returncode}: {command}\nstdout:\n{result.stdout}\nstderr:\n{result.stderr}"
        )
    return result


def git(repo: Path, *arguments: str) -> str:
    result = subprocess.run(["git", *arguments], cwd=repo, capture_output=True, text=True, check=True)
    return result.stdout.strip()


class IsolatedProtocolRepository:
    def __init__(self) -> None:
        self.temporary = tempfile.TemporaryDirectory(prefix="kuc-v071-receipt-")
        self.root = Path(self.temporary.name)
        self.repo = self.root / "repository"
        self.log = self.root / "execution.log"
        self.bin = self.root / "bin"
        self.platform = self.root / "platform"
        self.environment = {**os.environ, "PATH": f"{self.bin}:{os.environ['PATH']}", "PROTOCOL_LOG": str(self.log)}
        self.environment.pop("GITHUB_ACTIONS", None)
        # ホストのイベント種別が、疑似 PR の経路判定に混入するのを防ぐ。
        self.environment.pop("GITHUB_SHA", None)
        self.environment.pop("GITHUB_EVENT_NAME", None)
        self.environment.pop("GITHUB_EVENT_PATH", None)
        self.darwin_python = self.bin / "darwin-python3"
        self.linux_python = self.bin / "linux-python3"

    def __enter__(self) -> "IsolatedProtocolRepository":
        self.repo.mkdir()
        self.bin.mkdir()
        self._copy_candidate_scripts()
        self._write_fixture_executables()
        os.symlink(sys.executable, self.darwin_python)
        os.symlink(sys.executable, self.linux_python)
        self._write_fixture_sources()
        git(self.repo, "init", "--quiet")
        git(self.repo, "config", "user.email", "receipt@example.invalid")
        git(self.repo, "config", "user.name", "Receipt Protocol")
        git(self.repo, "add", ".")
        git(self.repo, "commit", "-m", "initial candidate")
        self._set_fixture_audit_fingerprint()
        git(self.repo, "add", "scripts/release/verification_state.py")
        git(self.repo, "commit", "-m", "set fixture audit fingerprint")
        return self

    def __exit__(self, *_: object) -> None:
        self.temporary.cleanup()

    def _copy_candidate_scripts(self) -> None:
        destination = self.repo / "scripts/release"
        destination.mkdir(parents=True)
        for name in (
            "verification_state.py",
            "assert-publication-admission.py",
            "metadata_pipeline.py",
            "trusted_metadata_admission.py",
            "native_candidate_artifacts.py",
            "validation_scope.py",
        ):
            shutil.copy2(ROOT / "scripts/release" / name, destination / name)
        for name in ("ci_verification_state.py", "verify-reusable-release-evidence.py"):
            shutil.copy2(ROOT / "scripts/release" / name, destination / name)
        shutil.copy2(ROOT / "scripts/release/ci_head_reuse.py", destination / "ci_head_reuse.py")
        shutil.copy2(ROOT / "scripts/release/metadata_attestation.py", destination / "metadata_attestation.py")
        for name in (
            "test_assert_v070_recovery.py",
            "test_native_ime_contract_ci.py",
            "test_native_candidate_artifacts.py",
            "test_release_validation_scope.py",
            "test_scoped_ci_contract.py",
            "test_verification_state.py",
            "test_trusted_metadata_admission.py",
            "test_trusted_metadata_verification.py",
        ):
            shutil.copy2(ROOT / "scripts" / name, self.repo / "scripts" / name)

    def _write_fixture_executables(self) -> None:
        (self.bin / "rtk").write_text("#!/bin/sh\n[ \"$1\" = proxy ] && shift\nexec \"$@\"\n", encoding="utf-8")
        (self.bin / "cargo").write_text("#!/bin/sh\necho 'cargo fixture 1.0'\n", encoding="utf-8")
        (self.bin / "rustc").write_text("#!/bin/sh\necho 'rustc fixture 1.0'\n", encoding="utf-8")
        (self.bin / "gh").write_text(
            """#!/usr/bin/env python3
import json
import os
import sys

repository = "owner/repository"
head = os.environ["PROTOCOL_HEAD"]
checks = [
    ("test-and-build.yml", "Test and Build (macos-latest)"),
    ("test-and-build.yml", "Test and Build (ubuntu-24.04)"),
    ("test-and-build.yml", "Test and Build (windows-latest)"),
    ("native-ime-contract.yml", "Compile contract (macos-latest)"),
    ("native-ime-contract.yml", "Compile contract (ubuntu-24.04)"),
    ("native-ime-contract.yml", "Compile contract (windows-latest)"),
    ("release-preflight.yml", "preflight"),
]
arguments = sys.argv[1:]
if arguments[:2] == ["api", f"repos/{repository}/pulls/17"]:
    print(json.dumps({"head": {"sha": head}}))
elif arguments[:4] == ["api", "--paginate", "--slurp", f"repos/{repository}/issues/17/comments?per_page=100"]:
    body = f'<!-- codex-review-state:v1 {{"code_review":{{"commit_sha":"{head}","status":"completed"}}}} -->'
    print(json.dumps([[{"id": 1, "updated_at": "2026-11-29T00:00:00Z", "user": {"login": "chatgpt-codex-connector[bot]", "type": "Bot"}, "body": body}]]))
elif arguments[:2] == ["api", "graphql"]:
    print(json.dumps([{"data": {"repository": {"pullRequest": {"reviewThreads": {"nodes": [{"isResolved": True}]}}}}}]))
elif arguments[:2] == ["pr", "view"]:
    rollup = [
        {"name": name, "status": "COMPLETED", "conclusion": "SUCCESS", "detailsUrl": f"https://github.com/{repository}/actions/runs/{index}"}
        for index, (_, name) in enumerate(checks, start=1)
    ]
    print(json.dumps({"headRefOid": head, "statusCheckRollup": rollup}))
elif arguments[:2] == ["api", f"repos/{repository}/actions/runs/{arguments[-1].rsplit('/', 1)[-1]}"]:
    index = int(arguments[-1].rsplit("/", 1)[-1])
    workflow, _ = checks[index - 1]
    print(json.dumps({"head_sha": head, "event": "pull_request", "path": f".github/workflows/{workflow}", "repository": {"full_name": repository}, "status": "completed", "conclusion": "success", "created_at": "2026-11-29T00:00:00Z", "run_attempt": 1}))
else:
    raise SystemExit(f"unexpected gh invocation: {arguments!r}")
""",
            encoding="utf-8",
        )
        for executable in self.bin.iterdir():
            executable.chmod(0o755)

    def _write_fixture_sources(self) -> None:
        (self.repo / ".github/workflows").mkdir(parents=True)
        (self.repo / ".github/workflows/release.yml").write_text("name: before\n", encoding="utf-8")
        (self.repo / "src").mkdir()
        (self.repo / "src/product.rs").write_text("pub fn stable() {}\n", encoding="utf-8")
        (self.repo / "Justfile").write_text('local-verification-pipeline:\n    @printf "pipeline\\n" >> "$PROTOCOL_LOG"\n', encoding="utf-8")
        for name, _ in CONFIGURATION_TESTS:
            workflow_reader = '' if name == 'test_scope_receipt.py' else 'WORKFLOW_PATH = ".github/workflows"\n'
            (self.repo / "scripts" / name).write_text(
                f'from pathlib import Path\nimport os\nimport sys\n{workflow_reader}Path(os.environ["PROTOCOL_LOG"]).open("a", encoding="utf-8").write(f"{name}:{{\" \".join(sys.argv[1:])}}:{{sys.executable}}\\n")\n',
                encoding="utf-8",
            )
        for name, _ in DOCUMENTATION_TESTS:
            source = f'from pathlib import Path\nimport os\nimport sys\nPath(os.environ["PROTOCOL_LOG"]).open("a", encoding="utf-8").write(f"{name}:{{\" \".join(sys.argv[1:])}}:{{sys.executable}}\\n")\n'
            if name == "assert-kuc-release-readiness.py":
                source += 'WORKFLOW_PATH = ".github/workflows"\ndocument = Path.cwd() / "docs/directory-structure.md"\nif document.is_file() and "BROKEN" in document.read_text(encoding="utf-8"): raise SystemExit(23)\n'
            (self.repo / "scripts" / name).write_text(source, encoding="utf-8")
        for name in WORKFLOW_READERS_OUTSIDE_CONFIGURATION_PIPELINE:
            (self.repo / "scripts" / name).write_text(
                'WORKFLOW_PATH = ".github/workflows"\n',
                encoding="utf-8",
            )
        # This arbitrary helper is deliberately not an audited workflow reader
        # or a scoped tool. A change must therefore require a full proof.
        (self.repo / "scripts/kuc_guardrails.py").write_text(
            "def validate() -> None:\n    pass\n",
            encoding="utf-8",
        )

    def _set_fixture_audit_fingerprint(self) -> None:
        state = self.repo / "scripts/release/verification_state.py"
        spec = importlib.util.spec_from_file_location("fixture_state", state)
        assert spec and spec.loader
        module = importlib.util.module_from_spec(spec)
        previous = sys.dont_write_bytecode
        sys.dont_write_bytecode = True
        try:
            spec.loader.exec_module(module)
        finally:
            sys.dont_write_bytecode = previous
        source = state.read_text(encoding="utf-8")
        state.write_text(
            source.replace(
                module.AUDITED_NON_CONFIGURATION_SOURCE_FINGERPRINT,
                module.workflow_source_audit_fingerprint(self.repo),
            ),
            encoding="utf-8",
        )

    def break_toolchain(self) -> None:
        for name in ("cargo", "rustc"):
            (self.bin / name).write_text("#!/bin/sh\nexit 97\n", encoding="utf-8")
            (self.bin / name).chmod(0o755)

    def ci_environment(self) -> dict[str, str]:
        self.platform.mkdir(exist_ok=True)
        (self.platform / "sitecustomize.py").write_text(
            'import os\nimport sys\nif os.environ.get("FORCED_SYS_PLATFORM"):\n    sys.platform = os.environ["FORCED_SYS_PLATFORM"]\n',
            encoding="utf-8",
        )
        inherited = self.environment.get("PYTHONPATH", "")
        return {
            **self.environment,
            "PYTHONPATH": f"{self.platform}:{inherited}" if inherited else str(self.platform),
            "FORCED_SYS_PLATFORM": "linux",
        }

    def produce_then_refresh(self) -> str:
        state = self.repo / "scripts/release/verification_state.py"
        run([str(self.darwin_python), str(state), "--repo", str(self.repo), "produce"], self.repo, self.environment)
        git(self.repo, "add", "ci/local-verification.json")
        git(self.repo, "commit", "-m", "record product receipt")
        (self.repo / ".github/workflows/release.yml").write_text("name: after\n", encoding="utf-8")
        git(self.repo, "add", ".github/workflows/release.yml")
        git(self.repo, "commit", "-m", "workflow only")
        run([str(self.linux_python), str(state), "--repo", str(self.repo), "refresh"], self.repo, self.environment)
        git(self.repo, "add", "ci/local-verification.json")
        git(self.repo, "commit", "-m", "record workflow receipt")
        head = git(self.repo, "rev-parse", "HEAD")
        self.environment["PROTOCOL_HEAD"] = head
        return head

    def verify_full_gate(self, expected: int = 0, environment: dict[str, str] | None = None) -> subprocess.CompletedProcess[str]:
        state = self.repo / "scripts/release/verification_state.py"
        return run(
            [str(self.linux_python), str(state), "--repo", str(self.repo), "verify", "--full-gate", "--repository", REPOSITORY, "--pr-number", str(PR_NUMBER), "--expected-pr-head", self.environment["PROTOCOL_HEAD"]],
            self.repo,
            environment or self.environment,
            expected,
        )


class ReceiptRefreshSubprocessTests(unittest.TestCase):
    def test_product_change_then_full_proof_allows_workflow_only_refresh(self) -> None:
        with IsolatedProtocolRepository() as fixture:
            state = fixture.repo / "scripts/release/verification_state.py"
            (fixture.repo / "product-source.rs").write_text("fn updated() {}\n", encoding="utf-8")
            git(fixture.repo, "add", "product-source.rs")
            git(fixture.repo, "commit", "-m", "product change")
            run([str(fixture.darwin_python), str(state), "--repo", str(fixture.repo), "produce"], fixture.repo, fixture.environment)
            git(fixture.repo, "add", "ci/local-verification.json")
            git(fixture.repo, "commit", "-m", "record product receipt")
            workflow = fixture.repo / ".github/workflows/release.yml"
            workflow.write_text(workflow.read_text(encoding="utf-8") + "\n# refresh\n", encoding="utf-8")
            git(fixture.repo, "add", ".github/workflows/release.yml")
            git(fixture.repo, "commit", "-m", "workflow only")
            run([str(fixture.linux_python), str(state), "--repo", str(fixture.repo), "refresh"], fixture.repo, fixture.environment)

    def test_produce_refresh_full_gate_and_publication_admission(self) -> None:
        with patch.dict(os.environ, {"GITHUB_EVENT_NAME": "workflow_dispatch", "GITHUB_EVENT_PATH": "/runner/event.json"}):
            with IsolatedProtocolRepository() as fixture:
                head = fixture.produce_then_refresh()
                receipt = json.loads((fixture.repo / "ci/local-verification.json").read_text(encoding="utf-8"))
                self.assertEqual(sys.platform, receipt["local_context"]["platform"])
                fixture.break_toolchain()
                ci_environment = fixture.ci_environment()
                fixture.verify_full_gate(environment=ci_environment)
                merge = git(fixture.repo, "commit", "--allow-empty", "-m", "merge checkout")
                merge_sha = git(fixture.repo, "rev-parse", "HEAD")
                event = fixture.root / "closed.json"
                event.write_text(json.dumps({"action": "closed", "pull_request": {"number": PR_NUMBER, "merged": True, "merged_at": "2026-11-29T00:00:00Z", "merge_commit_sha": merge_sha, "base": {"ref": "master"}, "head": {"ref": "release/v0.7.1", "sha": head, "repo": {"full_name": REPOSITORY}}}}), encoding="utf-8")
                environment = {**ci_environment, "GITHUB_ACTIONS": "true", "GITHUB_SHA": merge_sha}
                admission = fixture.repo / "scripts/release/assert-publication-admission.py"
                result = run([sys.executable, str(admission), "--repository", REPOSITORY, "--event-path", str(event), "--sha", merge_sha, "--cwd", str(fixture.repo)], fixture.repo, environment)
                self.assertIn('"publication_admitted": true', result.stdout)
                self.assertEqual(
                    fixture.log.read_text(encoding="utf-8").splitlines(),
                    [
                        "pipeline",
                        *documentation_logs(fixture, fixture.darwin_python),
                        *[configuration_log(name, arguments, fixture.linux_python) for name, arguments in CONFIGURATION_TESTS],
                    ],
                )

    def test_tampered_configuration_result_is_rejected_before_github_lookup(self) -> None:
        with IsolatedProtocolRepository() as fixture:
            fixture.produce_then_refresh()
            receipt = fixture.repo / "ci/local-verification.json"
            payload = json.loads(receipt.read_text(encoding="utf-8"))
            payload["configuration_results"][0]["exit_code"] = 1
            receipt.write_text(json.dumps(payload), encoding="utf-8")
            git(fixture.repo, "add", "ci/local-verification.json")
            git(fixture.repo, "commit", "-m", "tampered receipt")
            fixture.environment["PROTOCOL_HEAD"] = git(fixture.repo, "rev-parse", "HEAD")
            result = fixture.verify_full_gate(expected=1)
            self.assertIn('"admit_full_gate": false', result.stdout)
            self.assertNotIn("unexpected gh invocation", result.stderr)

    def test_tampered_documentation_result_is_rejected_before_github_lookup(self) -> None:
        with IsolatedProtocolRepository() as fixture:
            fixture.produce_then_refresh()
            receipt = fixture.repo / "ci/local-verification.json"
            payload = json.loads(receipt.read_text(encoding="utf-8"))
            payload["documentation_results"][0]["exit_code"] = 1
            receipt.write_text(json.dumps(payload), encoding="utf-8")
            git(fixture.repo, "add", "ci/local-verification.json")
            git(fixture.repo, "commit", "-m", "tampered documentation receipt")
            fixture.environment["PROTOCOL_HEAD"] = git(fixture.repo, "rev-parse", "HEAD")
            result = fixture.verify_full_gate(expected=1)
            self.assertIn('"admit_full_gate": false', result.stdout)
            self.assertNotIn("unexpected gh invocation", result.stderr)

    def test_product_change_after_refresh_is_rejected_before_github_lookup(self) -> None:
        with IsolatedProtocolRepository() as fixture:
            fixture.produce_then_refresh()
            (fixture.repo / "src/product.rs").write_text("pub fn changed() {}\n", encoding="utf-8")
            git(fixture.repo, "add", "src/product.rs")
            git(fixture.repo, "commit", "-m", "product change")
            fixture.environment["PROTOCOL_HEAD"] = git(fixture.repo, "rev-parse", "HEAD")
            result = fixture.verify_full_gate(expected=1)
            self.assertIn('"admit_full_gate": false', result.stdout)
            self.assertNotIn("unexpected gh invocation", result.stderr)

    def test_documentation_change_refreshes_without_repeating_product_pipeline(self) -> None:
        with IsolatedProtocolRepository() as fixture:
            fixture.produce_then_refresh()
            (fixture.repo / "docs").mkdir()
            (fixture.repo / "docs/notes.md").write_text("evidence\n", encoding="utf-8")
            git(fixture.repo, "add", "docs/notes.md")
            git(fixture.repo, "commit", "-m", "documentation")
            state = fixture.repo / "scripts/release/verification_state.py"
            run([str(fixture.linux_python), str(state), "--repo", str(fixture.repo), "refresh"], fixture.repo, fixture.environment)
            git(fixture.repo, "add", "ci/local-verification.json")
            git(fixture.repo, "commit", "-m", "record documentation receipt")
            fixture.environment["PROTOCOL_HEAD"] = git(fixture.repo, "rev-parse", "HEAD")
            fixture.verify_full_gate()
            (fixture.repo / "docs/notes.md").write_text("updated evidence\n", encoding="utf-8")
            git(fixture.repo, "add", "docs/notes.md")
            git(fixture.repo, "commit", "-m", "more documentation")
            run([str(fixture.linux_python), str(state), "--repo", str(fixture.repo), "refresh"], fixture.repo, fixture.environment)
            self.assertEqual(
                fixture.log.read_text(encoding="utf-8").splitlines().count("pipeline"), 1,
            )

    def test_documentation_and_product_change_rejects_refresh(self) -> None:
        with IsolatedProtocolRepository() as fixture:
            state = fixture.repo / "scripts/release/verification_state.py"
            run([str(fixture.darwin_python), str(state), "--repo", str(fixture.repo), "produce"], fixture.repo, fixture.environment)
            git(fixture.repo, "add", "ci/local-verification.json")
            git(fixture.repo, "commit", "-m", "record product receipt")
            (fixture.repo / "docs").mkdir()
            (fixture.repo / "docs/notes.md").write_text("evidence\n", encoding="utf-8")
            (fixture.repo / "src/product.rs").write_text("pub fn changed() {}\n", encoding="utf-8")
            git(fixture.repo, "add", "docs/notes.md", "src/product.rs")
            git(fixture.repo, "commit", "-m", "mixed change")
            run([str(fixture.linux_python), str(state), "--repo", str(fixture.repo), "refresh"], fixture.repo, fixture.environment, expected=1)
            self.assertEqual(initial_proof_log(fixture), fixture.log.read_text(encoding="utf-8").splitlines())

    def test_documentation_change_runs_documentation_check_without_configuration_checks(self) -> None:
        with IsolatedProtocolRepository() as fixture:
            state = fixture.repo / "scripts/release/verification_state.py"
            (fixture.repo / "product-source.rs").write_text("fn updated() {}\n", encoding="utf-8")
            git(fixture.repo, "add", "product-source.rs")
            git(fixture.repo, "commit", "-m", "update product source before full verification")
            run([str(fixture.darwin_python), str(state), "--repo", str(fixture.repo), "produce"], fixture.repo, fixture.environment)
            git(fixture.repo, "add", "ci/local-verification.json")
            git(fixture.repo, "commit", "-m", "record product receipt")
            (fixture.repo / "docs").mkdir()
            (fixture.repo / "docs/guardrail.md").write_text("guardrails consume this\n", encoding="utf-8")
            git(fixture.repo, "add", "docs/guardrail.md")
            git(fixture.repo, "commit", "-m", "documentation input")
            run([str(fixture.linux_python), str(state), "--repo", str(fixture.repo), "refresh"], fixture.repo, fixture.environment)
            self.assertEqual(
                fixture.log.read_text(encoding="utf-8").splitlines(),
                [
                    "pipeline",
                    *documentation_logs(fixture, fixture.darwin_python),
                    *documentation_logs(fixture, fixture.linux_python),
                ],
            )

    def test_agents_rule_change_runs_documentation_check_without_product_pipeline(self) -> None:
        with IsolatedProtocolRepository() as fixture:
            state = fixture.repo / "scripts/release/verification_state.py"
            run([str(fixture.darwin_python), str(state), "--repo", str(fixture.repo), "produce"], fixture.repo, fixture.environment)
            git(fixture.repo, "add", "ci/local-verification.json")
            git(fixture.repo, "commit", "-m", "record product receipt")
            (fixture.repo / "AGENTS.md").write_text("rule-only update\n", encoding="utf-8")
            git(fixture.repo, "add", "AGENTS.md")
            git(fixture.repo, "commit", "-m", "rule only")
            run([str(fixture.linux_python), str(state), "--repo", str(fixture.repo), "refresh"], fixture.repo, fixture.environment)
            self.assertEqual(
                fixture.log.read_text(encoding="utf-8").splitlines(),
                [
                    "pipeline",
                    *documentation_logs(fixture, fixture.darwin_python),
                    *documentation_logs(fixture, fixture.linux_python),
                ],
            )

    def test_broken_documentation_rejects_refresh_before_configuration_checks(self) -> None:
        with IsolatedProtocolRepository() as fixture:
            state = fixture.repo / "scripts/release/verification_state.py"
            run([str(fixture.darwin_python), str(state), "--repo", str(fixture.repo), "produce"], fixture.repo, fixture.environment)
            git(fixture.repo, "add", "ci/local-verification.json")
            git(fixture.repo, "commit", "-m", "record product receipt")
            (fixture.repo / "docs").mkdir()
            (fixture.repo / "docs/directory-structure.md").write_text("BROKEN\n", encoding="utf-8")
            git(fixture.repo, "add", "docs/directory-structure.md")
            git(fixture.repo, "commit", "-m", "broken documentation")
            run([str(fixture.linux_python), str(state), "--repo", str(fixture.repo), "refresh"], fixture.repo, fixture.environment, expected=1)
            self.assertEqual(
                fixture.log.read_text(encoding="utf-8").splitlines(),
                [*initial_proof_log(fixture), *documentation_logs(fixture, fixture.linux_python)],
            )

    def test_configuration_reader_change_requires_full_product_verification(self) -> None:
        with IsolatedProtocolRepository() as fixture:
            state = fixture.repo / "scripts/release/verification_state.py"
            run([str(fixture.darwin_python), str(state), "--repo", str(fixture.repo), "produce"], fixture.repo, fixture.environment)
            git(fixture.repo, "add", "ci/local-verification.json")
            git(fixture.repo, "commit", "-m", "record product receipt")
            reader = fixture.repo / "scripts/kuc_guardrails.py"
            reader.write_text(reader.read_text(encoding="utf-8") + "# refreshes this reader\n", encoding="utf-8")
            git(fixture.repo, "add", "scripts/kuc_guardrails.py")
            git(fixture.repo, "commit", "-m", "update workflow inspection")
            result = run([str(fixture.linux_python), str(state), "--repo", str(fixture.repo), "refresh"], fixture.repo, fixture.environment, expected=1)
            self.assertTrue(
                "full product verification is required" in result.stderr
                or "refreshable source audit changed" in result.stderr
            )
            self.assertEqual(initial_proof_log(fixture), fixture.log.read_text(encoding="utf-8").splitlines())

    def test_wrapper_change_rejects_refresh_before_configuration_checks(self) -> None:
        with IsolatedProtocolRepository() as fixture:
            state = fixture.repo / "scripts/release/verification_state.py"
            fixture.environment["RUSTC_WRAPPER"] = str(fixture.darwin_python)
            run([str(fixture.darwin_python), str(state), "--repo", str(fixture.repo), "produce"], fixture.repo, fixture.environment)
            git(fixture.repo, "add", "ci/local-verification.json")
            git(fixture.repo, "commit", "-m", "record product receipt")
            (fixture.repo / ".github/workflows/release.yml").write_text("name: after\n", encoding="utf-8")
            git(fixture.repo, "add", ".github/workflows/release.yml")
            git(fixture.repo, "commit", "-m", "workflow only")
            refresh_environment = {key: value for key, value in fixture.environment.items() if key != "RUSTC_WRAPPER"}
            result = run([str(fixture.linux_python), str(state), "--repo", str(fixture.repo), "refresh"], fixture.repo, refresh_environment, expected=1)
            self.assertIn("full product evidence environment does not match", result.stderr)
            self.assertEqual(initial_proof_log(fixture), fixture.log.read_text(encoding="utf-8").splitlines())

    def test_workflow_file_addition_removal_or_unknown_modification_rejects_refresh_before_configuration_checks(self) -> None:
        for change in ("addition", "removal", "unknown-modification"):
            with self.subTest(change=change), IsolatedProtocolRepository() as fixture:
                state = fixture.repo / "scripts/release/verification_state.py"
                unknown = fixture.repo / ".github/workflows/uncovered.yml"
                if change == "unknown-modification":
                    unknown.write_text("name: before\n", encoding="utf-8")
                    git(fixture.repo, "add", "--all")
                    git(fixture.repo, "commit", "-m", "unknown workflow base")
                run([str(fixture.darwin_python), str(state), "--repo", str(fixture.repo), "produce"], fixture.repo, fixture.environment)
                git(fixture.repo, "add", "ci/local-verification.json")
                git(fixture.repo, "commit", "-m", "record product receipt")
                workflow = fixture.repo / ".github/workflows/release.yml"
                if change == "addition":
                    (fixture.repo / ".github/workflows/added.yml").write_text("name: added\n", encoding="utf-8")
                elif change == "removal":
                    workflow.unlink()
                else:
                    unknown.write_text("name: after\n", encoding="utf-8")
                git(fixture.repo, "add", "--all")
                git(fixture.repo, "commit", "-m", f"workflow {change}")
                result = run([str(fixture.linux_python), str(state), "--repo", str(fixture.repo), "refresh"], fixture.repo, fixture.environment, expected=1)
                self.assertTrue(
                    "full product verification is required" in result.stderr
                or "receipt refresh requires" in result.stderr
                )
                self.assertEqual(initial_proof_log(fixture), fixture.log.read_text(encoding="utf-8").splitlines())

    def test_new_workflow_reader_after_full_produce_blocks_refresh(self) -> None:
        with IsolatedProtocolRepository() as fixture:
            state = fixture.repo / "scripts/release/verification_state.py"
            reader = fixture.repo / "scripts/new_workflow_reader.py"
            reader.write_text('WORKFLOW_PATH = ".github/workflows/uncovered.yml"\n', encoding="utf-8")
            git(fixture.repo, "add", "scripts/new_workflow_reader.py")
            git(fixture.repo, "commit", "-m", "add workflow reader")
            run([str(fixture.darwin_python), str(state), "--repo", str(fixture.repo), "produce"], fixture.repo, fixture.environment)
            git(fixture.repo, "add", "ci/local-verification.json")
            git(fixture.repo, "commit", "-m", "record full product evidence")
            (fixture.repo / ".github/workflows/release.yml").write_text("name: changed\n", encoding="utf-8")
            git(fixture.repo, "add", ".github/workflows/release.yml")
            git(fixture.repo, "commit", "-m", "workflow change")
            result = run([str(fixture.linux_python), str(state), "--repo", str(fixture.repo), "refresh"], fixture.repo, fixture.environment, expected=1)
            self.assertIn("refreshable source audit changed", result.stderr)
            self.assertEqual(initial_proof_log(fixture), fixture.log.read_text(encoding="utf-8").splitlines())

    def test_audit_fingerprint_constant_mismatch_blocks_refresh_before_configuration_checks(self) -> None:
        with IsolatedProtocolRepository() as fixture:
            state = fixture.repo / "scripts/release/verification_state.py"
            run([str(fixture.darwin_python), str(state), "--repo", str(fixture.repo), "produce"], fixture.repo, fixture.environment)
            git(fixture.repo, "add", "ci/local-verification.json")
            git(fixture.repo, "commit", "-m", "record product receipt")
            source = state.read_text(encoding="utf-8")
            state.write_text(
                source.replace(
                    "AUDITED_NON_CONFIGURATION_SOURCE_FINGERPRINT = \""
                    + source.split("AUDITED_NON_CONFIGURATION_SOURCE_FINGERPRINT = \"")[1].split("\"")[0]
                    + "\"",
                    "AUDITED_NON_CONFIGURATION_SOURCE_FINGERPRINT = \""
                    + "0" * 64
                    + "\"",
                ),
                encoding="utf-8",
            )
            git(fixture.repo, "add", "scripts/release/verification_state.py")
            git(fixture.repo, "commit", "-m", "stale audit fingerprint")
            (fixture.repo / ".github/workflows/release.yml").write_text("name: changed\n", encoding="utf-8")
            git(fixture.repo, "add", ".github/workflows/release.yml")
            git(fixture.repo, "commit", "-m", "workflow change")
            result = run([str(fixture.linux_python), str(state), "--repo", str(fixture.repo), "refresh"], fixture.repo, fixture.environment, expected=1)
            self.assertIn("refreshable source audit changed", result.stderr)
            self.assertEqual(initial_proof_log(fixture), fixture.log.read_text(encoding="utf-8").splitlines())


if __name__ == "__main__":
    unittest.main()
