from __future__ import annotations
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path
from verification_state import context_digest, local_context
from check_scoped_validation_context import (
    ROOT,
    SCOPE_TESTS,
    STAGED_PROOF_RELATIVE,
    TESTS_BY_CHANGED_PATH,
    WINDOWS_UNSUPPORTED_TESTS,
)


def changed_paths(base: str | None, head: str | None, staged: bool) -> set[str]:
    arguments = ["git", "diff", "--name-only", "--no-renames"]
    if staged:
        arguments.append("--cached")
    else:
        if base is None or head is None:
            raise ValueError("scoped validation requires --staged or both --base and --head")
        arguments.extend((base, head))
    result = subprocess.run(
        [*arguments, "--"],
        cwd=ROOT,
        text=True,
        check=True,
        capture_output=True,
    )
    return {line for line in result.stdout.splitlines() if line}


def selected_tests(changed: set[str], platform: str | None = None) -> tuple[str, ...]:
    selected = (*SCOPE_TESTS, *(test for path in sorted(changed) for test in TESTS_BY_CHANGED_PATH[path]))
    if (platform or sys.platform).startswith("win"):
        selected = tuple(test for test in selected if test not in WINDOWS_UNSUPPORTED_TESTS)
    return tuple(dict.fromkeys(selected))


def command_output(repo: Path, *arguments: str, strip: bool = True) -> str:
    value = subprocess.check_output(["git", *arguments], cwd=repo, text=True)
    return value.strip() if strip else value


def staged_input_snapshot(repo: Path) -> dict[str, object]:
    status = command_output(repo, "status", "--porcelain=v1", "--untracked-files=all", strip=False)
    rows = [line for line in status.splitlines() if line]
    if any(len(line) < 3 or line.startswith("??") or line[1] != " " for line in rows):
        raise ValueError("staged proof requires no unstaged or untracked inputs")
    return {
        "head": command_output(repo, "rev-parse", "HEAD"),
        "staged_tree": command_output(repo, "write-tree"),
        "changed_paths": sorted(command_output(repo, "diff", "--cached", "--name-only", "--no-renames").splitlines()),
    }


def proof_environment(repo: Path) -> tuple[dict[str, object], str] | None:
    """Use the release receipt's executable and Cargo-configuration identity."""
    try:
        context = local_context(repo)
        digest = context_digest(context)
    except (OSError, ValueError, subprocess.CalledProcessError):
        return None
    return (context, digest) if digest is not None else None


def proof_path(repo: Path) -> Path:
    common = command_output(repo, "rev-parse", "--git-common-dir")
    directory = Path(common)
    if not directory.is_absolute():
        directory = repo / directory
    return directory.resolve() / STAGED_PROOF_RELATIVE


def write_staged_proof(
    repo: Path,
    before: dict[str, object],
    environment: tuple[dict[str, object], str],
    changed: set[str],
    targets: tuple[str, ...],
    results: list[dict[str, object]],
) -> Path | None:
    """Atomically preserve a success only for the exact staged Git inputs."""
    if before["changed_paths"] != sorted(changed):
        raise ValueError("staged proof changed paths do not match the staged tree")
    if len(results) != len(targets) or any(
        result != {"command": ["python3", target], "exit_code": 0}
        for result, target in zip(results, targets, strict=True)
    ):
        raise ValueError("staged proof requires every selected test to succeed")
    if proof_environment(repo) != environment:
        return None
    payload = {
        "schema_version": 1,
        **before,
        "targets": list(targets),
        "results": results,
        "local_context": environment[0],
        "environment_digest": environment[1],
    }
    destination = proof_path(repo)
    destination.parent.mkdir(parents=True, exist_ok=True)
    descriptor, temporary = tempfile.mkstemp(prefix=".staged-proof-", dir=destination.parent)
    try:
        with os.fdopen(descriptor, "w", encoding="utf-8") as output:
            json.dump(payload, output, sort_keys=True)
            output.write("\n")
            output.flush()
            os.fsync(output.fileno())
        if staged_input_snapshot(repo) != before:
            raise ValueError("staged inputs changed while scoped tests were running")
        os.replace(temporary, destination)
        if os.name != "nt":
            directory = os.open(destination.parent, os.O_RDONLY)
            try:
                os.fsync(directory)
            finally:
                os.close(directory)
    except BaseException:
        Path(temporary).unlink(missing_ok=True)
        raise
    return destination
