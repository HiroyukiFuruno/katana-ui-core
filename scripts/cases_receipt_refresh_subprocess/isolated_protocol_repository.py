from __future__ import annotations
from pathlib import Path
import os
import tempfile
from .enter import EnterMethods
from .set_fixture_audit_fingerprint import SetFixtureAuditFingerprintMethods


class IsolatedProtocolRepository(
    EnterMethods,
    SetFixtureAuditFingerprintMethods,
):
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
