from __future__ import annotations
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from .isolated_protocol_repository import IsolatedProtocolRepository
from pathlib import Path
import subprocess
from .context import DOCUMENTATION_TESTS


def configuration_log(name: str, arguments: tuple[str, ...], python: Path) -> str:
    return f"{name}:{' '.join(arguments)}:{python}"


def documentation_logs(fixture: "IsolatedProtocolRepository", python: Path) -> list[str]:
    return [configuration_log(name, arguments, python) for name, arguments in DOCUMENTATION_TESTS]


def initial_proof_log(fixture: "IsolatedProtocolRepository") -> list[str]:
    return ["pipeline", *documentation_logs(fixture, fixture.darwin_python)]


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
