from __future__ import annotations
from contextlib import contextmanager
import os
from pathlib import Path
import subprocess
import tempfile


@contextmanager
def test_tool_identities():
    """local_context の fail-closed な実ツール検出をテスト環境でも満たす。"""
    with tempfile.TemporaryDirectory() as directory:
        tool_dir = Path(directory)
        for name in ("rtk", "just"):
            executable = tool_dir / (name + (".cmd" if os.name == "nt" else ""))
            executable.write_text("#!/bin/sh\nexit 0\n", encoding="utf-8")
            executable.chmod(0o755)
        original_path = os.environ["PATH"]
        os.environ["PATH"] = f"{tool_dir}{os.pathsep}{original_path}"
        try:
            yield
        finally:
            os.environ["PATH"] = original_path


def git(repo: Path, *arguments: str) -> None:
    subprocess.run(["git", *arguments], cwd=repo, check=True, capture_output=True, text=True)


@contextmanager
def temp_git_repository():
    with tempfile.TemporaryDirectory() as directory:
        repo = Path(directory) / "repository"
        repo.mkdir()
        git(repo, "init", "--quiet")
        git(repo, "config", "user.email", "test@example.invalid")
        git(repo, "config", "user.name", "Verification Test")
        (repo / "crates").mkdir()
        (repo / "Cargo.lock").write_text("lock\n", encoding="utf-8")
        (repo / "Justfile").write_text("check:\n    true\n", encoding="utf-8")
        (repo / "crates/core.rs").write_text("pub fn stable() {}\n", encoding="utf-8")
        git(repo, "add", ".")
        git(repo, "commit", "-m", "initial")
        with test_tool_identities():
            yield repo
