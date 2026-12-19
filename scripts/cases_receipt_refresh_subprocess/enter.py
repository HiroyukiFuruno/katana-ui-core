from __future__ import annotations
from typing import TYPE_CHECKING
import os

if TYPE_CHECKING:
    from .isolated_protocol_repository import IsolatedProtocolRepository
import shutil
import sys
from .configuration_log import git
from .context import (
    CONFIGURATION_TESTS,
    DOCUMENTATION_TESTS,
    ROOT,
)


class EnterMethods:
    def __enter__(self) -> "IsolatedProtocolRepository":
        self.repo.mkdir()
        (self.repo / ".gitignore").write_text("__pycache__/\n", encoding="utf-8")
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
        for source in (ROOT / "scripts/release").glob("*.py"):
            shutil.copy2(source, destination / source.name)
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
        for pattern in ("cases_*", "guardrail_cases", "kuc_release_readiness_support"):
            for directory in (ROOT / "scripts").glob(pattern):
                for source in directory.glob("*.py"):
                    if b".github/workflows" in source.read_bytes():
                        target = self.repo / source.relative_to(ROOT)
                        target.parent.mkdir(exist_ok=True)
                        shutil.copy2(source, target)
        for name, _ in CONFIGURATION_TESTS:
            workflow_reader = ""
            if b".github/workflows" in (ROOT / "scripts" / name).read_bytes():
                workflow_reader = 'WORKFLOW_PATH = ".github/workflows"\n'
            (self.repo / "scripts" / name).write_text(
                f'from pathlib import Path\nimport os\nimport sys\n{workflow_reader}Path(os.environ["PROTOCOL_LOG"]).open("a", encoding="utf-8").write(f"{name}:{{\" \".join(sys.argv[1:])}}:{{sys.executable}}\\n")\n',
                encoding="utf-8",
            )
        for name, _ in DOCUMENTATION_TESTS:
            source = f'from pathlib import Path\nimport os\nimport sys\nPath(os.environ["PROTOCOL_LOG"]).open("a", encoding="utf-8").write(f"{name}:{{\" \".join(sys.argv[1:])}}:{{sys.executable}}\\n")\n'
            if name == "assert-kuc-release-readiness.py":
                source += 'document = Path.cwd() / "docs/directory-structure.md"\nif document.is_file() and "BROKEN" in document.read_text(encoding="utf-8"): raise SystemExit(23)\n'
            (self.repo / "scripts" / name).write_text(source, encoding="utf-8")
        for name in ("test_receipt_refresh.py", "test_receipt_refresh_subprocess.py", "test_split_gate_evidence.py"):
            shutil.copy2(ROOT / "scripts" / name, self.repo / "scripts" / name)
        # This arbitrary helper is deliberately not an audited workflow reader
        # or a scoped tool. A change must therefore require a full proof.
        (self.repo / "scripts/kuc_guardrails.py").write_text(
            "def validate() -> None:\n    pass\n",
            encoding="utf-8",
        )
