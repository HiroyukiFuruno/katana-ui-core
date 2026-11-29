#!/usr/bin/env python3
"""Bind a successful local full guard to the exact tree that it validated."""

from __future__ import annotations

import argparse
from collections.abc import Mapping
import hashlib
import json
import os
import platform
import re
import shutil
import stat
import subprocess
import sys
import tempfile
import time
from pathlib import Path


SCHEMA_VERSION = 1
MAX_AGE_SECONDS = 15 * 60
SCOPE = "full"
COMMAND = ("just", "kuc-guardrails")
TREE = re.compile(r"^[0-9a-f]{40,64}$")
RECEIPT_IGNORED_ENVIRONMENT = frozenset({"KUC_GUARDRAILS_SCOPE", "KUC_HOOK_TRACE", "KUC_PUSH_CONFIRMED"})
ENVIRONMENT_EXACT_NAMES = frozenset(
    {
        "AR", "BINDGEN_EXTRA_CLANG_ARGS", "CC", "CFLAGS", "CI", "CPPFLAGS", "CPATH", "CXX", "CXXFLAGS",
        "HOME", "INCLUDE", "LANG", "LDFLAGS", "LIB", "LIBRARY_PATH", "MACOSX_DEPLOYMENT_TARGET", "MAKEFLAGS", "NM",
        "PATH", "PYENV_VERSION", "RANLIB", "SDKROOT", "STRIP", "TZ", "VIRTUAL_ENV",
    }
)
ENVIRONMENT_PREFIXES = (
    "AR_", "CARGO_", "CC_", "CMAKE_", "CXX_", "DYLD_", "LD_", "LLVM_", "PKG_CONFIG_", "PYTHON",
    "RANLIB_", "RUST", "KUC_", "LC_",
)


def command_output(repo: Path, *command: str) -> str:
    return subprocess.check_output(command, cwd=repo, text=True).strip()


def receipt_path(repo: Path) -> Path:
    value = Path(command_output(repo, "git", "rev-parse", "--git-path", "kuc-hook-receipts/kuc-guardrails-v1.json"))
    return value if value.is_absolute() else repo / value


def index_tree(repo: Path) -> str:
    value = command_output(repo, "git", "write-tree")
    if TREE.fullmatch(value) is None:
        raise ValueError("index tree is invalid")
    return value


def commit_tree(repo: Path, commit: str) -> str:
    value = command_output(repo, "git", "rev-parse", "--verify", f"{commit}^{{tree}}")
    if TREE.fullmatch(value) is None:
        raise ValueError("commit tree is invalid")
    return value


def staged_worktree_is_clean(repo: Path) -> bool:
    if subprocess.run(("git", "diff", "--quiet"), cwd=repo, check=False).returncode != 0:
        return False
    return not command_output(repo, "git", "ls-files", "--others", "--exclude-standard")


def checkout_is_clean(repo: Path) -> bool:
    return not command_output(repo, "git", "status", "--porcelain", "--untracked-files=all")


def tool_identity(command: str, argument: str) -> dict[str, object]:
    executable = shutil.which(command)
    if executable is None:
        return {"path": None, "returncode": None, "stdout": "", "stderr": "missing"}
    result = subprocess.run((executable, argument), check=False, capture_output=True, text=True)
    return {
        "path": str(Path(executable).resolve()),
        "returncode": result.returncode,
        "stdout": result.stdout,
        "stderr": result.stderr,
    }


def environment_variables(environ: Mapping[str, str] | None = None) -> dict[str, str]:
    source = os.environ if environ is None else environ
    names = sorted(
        name for name in source
        if name not in RECEIPT_IGNORED_ENVIRONMENT
        and (name in ENVIRONMENT_EXACT_NAMES or name.startswith(ENVIRONMENT_PREFIXES))
    )
    return {
        name: hashlib.sha256(source[name].encode("utf-8", "surrogateescape")).hexdigest()
        for name in names
    }


def cargo_configuration_identity(repo: Path) -> list[dict[str, object]]:
    paths: list[Path] = []
    directory = repo.resolve()
    while True:
        paths.extend((directory / ".cargo" / "config.toml", directory / ".cargo" / "config"))
        if directory.parent == directory:
            break
        directory = directory.parent
    cargo_home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    paths.extend((cargo_home / "config.toml", cargo_home / "config"))
    identities: list[dict[str, object]] = []
    for path in paths:
        resolved = path.expanduser().resolve(strict=False)
        if not resolved.is_file():
            identities.append({"path": str(resolved), "exists": False})
            continue
        identities.append({
            "path": str(resolved),
            "exists": True,
            "sha256": hashlib.sha256(resolved.read_bytes()).hexdigest(),
        })
    return identities


def environment_identity(repo: Path) -> dict[str, object]:
    return {
        "system": platform.system(),
        "machine": platform.machine(),
        "python": {"path": str(Path(sys.executable).resolve()), "version": sys.version},
        "cargo": tool_identity("cargo", "--version"),
        "rustc": tool_identity("rustc", "-Vv"),
        "just": tool_identity("just", "--version"),
        "variables": environment_variables(),
        "cargo_configuration": cargo_configuration_identity(repo),
    }


def now_seconds(now: int | None = None) -> int:
    return int(time.time()) if now is None else now


def capture(
    repo: Path,
    tree: str,
    receipt: Path | None = None,
    *,
    now: int | None = None,
    environment: dict[str, object] | None = None,
) -> Path:
    if TREE.fullmatch(tree) is None or index_tree(repo) != tree:
        raise ValueError("staged tree does not match the successful full guard input")
    if not staged_worktree_is_clean(repo):
        raise ValueError("staged worktree must be clean before recording a full guard receipt")
    created_at = now_seconds(now)
    path = receipt_path(repo) if receipt is None else receipt
    payload = {
        "schema_version": SCHEMA_VERSION,
        "scope": SCOPE,
        "command": list(COMMAND),
        "source_tree": tree,
        "created_at": created_at,
        "expires_at": created_at + MAX_AGE_SECONDS,
        "environment": environment_identity(repo) if environment is None else environment,
    }
    path.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile("w", encoding="utf-8", dir=path.parent, prefix=".kuc-guardrails-", suffix=".pending", delete=False) as temporary:
        temporary.write(json.dumps(payload, sort_keys=True) + "\n")
        temporary.flush()
        os.fsync(temporary.fileno())
        temporary_path = Path(temporary.name)
    temporary_path.chmod(0o600)
    os.replace(temporary_path, path)
    path.chmod(0o600)
    return path


def receipt_payload(path: Path) -> dict[str, object] | None:
    try:
        status = path.lstat()
        if not stat.S_ISREG(status.st_mode) or stat.S_IMODE(status.st_mode) != 0o600:
            return None
        value = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return None
    return value if isinstance(value, dict) else None


def accepted(
    repo: Path,
    commit: str,
    receipt: Path | None = None,
    *,
    now: int | None = None,
    environment: dict[str, object] | None = None,
) -> bool:
    if not checkout_is_clean(repo):
        return False
    payload = receipt_payload(receipt_path(repo) if receipt is None else receipt)
    if payload is None:
        return False
    created_at, expires_at = payload.get("created_at"), payload.get("expires_at")
    current_time = now_seconds(now)
    if (
        type(created_at) is not int
        or type(expires_at) is not int
        or created_at > current_time
        or expires_at < current_time
        or expires_at - created_at != MAX_AGE_SECONDS
    ):
        return False
    try:
        tree = commit_tree(repo, commit)
    except (OSError, subprocess.CalledProcessError, ValueError):
        return False
    return (
        payload.get("schema_version") == SCHEMA_VERSION
        and payload.get("scope") == SCOPE
        and payload.get("command") == list(COMMAND)
        and payload.get("source_tree") == tree
        and payload.get("environment") == (environment_identity(repo) if environment is None else environment)
    )


def main(arguments: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", type=Path, default=Path.cwd())
    sub = parser.add_subparsers(dest="command", required=True)
    capture_parser = sub.add_parser("capture")
    capture_parser.add_argument("--tree", required=True)
    verify_parser = sub.add_parser("verify")
    verify_parser.add_argument("--commit", required=True)
    args = parser.parse_args(arguments)
    try:
        if args.command == "capture":
            capture(args.repo.resolve(), args.tree)
        else:
            return 0 if accepted(args.repo.resolve(), args.commit) else 1
    except (OSError, subprocess.CalledProcessError, ValueError) as error:
        print(f"KUC full guard receipt: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
