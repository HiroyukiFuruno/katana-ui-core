from __future__ import annotations
import importlib.util
import subprocess
import sys
from .configuration_log import git, run
from .context import PR_NUMBER, REPOSITORY


class SetFixtureAuditFingerprintMethods:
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
