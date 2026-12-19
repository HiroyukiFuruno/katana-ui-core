from __future__ import annotations
import hashlib
import os
import subprocess
import sys
from datetime import datetime, timedelta, timezone
from pathlib import Path
from verify_reusable_release_evidence_context import COVERAGE_RUNTIME_ID_PATTERN, EXCLUDED_PREFIXES


def utc_now() -> datetime:
    return datetime.now(timezone.utc).replace(microsecond=0)


def iso(value: datetime) -> str:
    return value.isoformat().replace("+00:00", "Z")


def command(*args: str, cwd: Path) -> str:
    return subprocess.check_output(args, cwd=cwd, text=True).strip()


def content_digest(repo: Path) -> str:
    """Hash every tracked input except the evidence-only directory.

    Hashing the repository rather than a hand-maintained source list makes source,
    tests, fixtures, lockfiles, scripts, workflows and toolchain changes invalidate
    evidence by default.
    """
    dirty = command("git", "status", "--porcelain", "--untracked-files=all", cwd=repo)
    if dirty:
        raise ValueError("release evidence cannot be created or reused from a dirty tree")
    files = command("git", "ls-files", "-z", cwd=repo).split("\0")
    digest = hashlib.sha256()
    for relative in sorted(item for item in files if item and not item.startswith(EXCLUDED_PREFIXES)):
        path = repo / relative
        digest.update(relative.encode("utf-8"))
        digest.update(b"\0")
        digest.update(path.read_bytes())
        digest.update(b"\0")
    return digest.hexdigest()


def content_digest_at_revision(repo: Path, revision: str) -> str:
    """Hash an immutable Git tree without running its checked-in scripts."""
    files = subprocess.check_output(
        ("git", "ls-tree", "-r", "-z", "--name-only", revision), cwd=repo
    ).split(b"\0")
    digest = hashlib.sha256()
    for raw_relative in sorted(item for item in files if item):
        relative = raw_relative.decode("utf-8")
        if relative.startswith(EXCLUDED_PREFIXES):
            continue
        digest.update(raw_relative)
        digest.update(b"\0")
        digest.update(
            subprocess.check_output(("git", "show", f"{revision}:{relative}"), cwd=repo)
        )
        digest.update(b"\0")
    return digest.hexdigest()


def required_command(*args: str) -> str:
    try:
        value = command(*args, cwd=Path.cwd())
    except (OSError, subprocess.CalledProcessError) as error:
        raise ValueError(f"release evidence environment identity is unavailable: {' '.join(args)}") from error
    if not value:
        raise ValueError(f"release evidence environment identity is empty: {' '.join(args)}")
    return value


def required_environment(name: str) -> str:
    value = os.environ.get(name, "")
    if not value:
        raise ValueError(f"release evidence environment identity is missing {name}")
    return value


def required_file_digest(path: Path) -> str:
    try:
        return hashlib.sha256(path.read_bytes()).hexdigest()
    except OSError as error:
        raise ValueError(f"release evidence environment identity cannot read {path}") from error


def os_release_identity() -> str:
    try:
        values = dict(
            line.split("=", 1)
            for line in Path("/etc/os-release").read_text(encoding="utf-8").splitlines()
            if "=" in line
        )
        return f"{values['ID']}:{values['VERSION_ID']}"
    except (OSError, KeyError) as error:
        raise ValueError("release evidence environment identity cannot read /etc/os-release") from error


def package_identity(package: str) -> str:
    value = required_command("dpkg-query", "-W", "-f=${db:Status-Abbrev} ${Version}", package)
    status, *version = value.split(maxsplit=1)
    if status != "ii" or len(version) != 1:
        raise ValueError(f"release evidence environment identity package is not installed: {package}")
    return f"{package}={version[0]}"


def coverage_image_runtime_identity() -> str:
    """Return the content identity of the exact coverage image used by release-check.

    The image tag is only an input locator.  The helper hashes Docker's runtime
    content (layers and config), so a rebuilt tag cannot silently reuse evidence
    produced with a different coverage runtime.
    """
    image = required_environment("KUC_COVERAGE_IMAGE")
    helper = Path(__file__).parents[1] / "coverage" / "image-runtime-id.py"
    try:
        inspect = subprocess.run(
            ("docker", "image", "inspect", image),
            check=True,
            capture_output=True,
            text=True,
        )
        identity = subprocess.run(
            (sys.executable, str(helper)),
            check=True,
            input=inspect.stdout,
            capture_output=True,
            text=True,
        ).stdout.strip()
    except (OSError, subprocess.CalledProcessError) as error:
        raise ValueError("release evidence coverage image runtime identity is unavailable") from error
    if not identity.startswith(COVERAGE_RUNTIME_ID_PATTERN) or len(identity) != 82:
        raise ValueError("release evidence coverage image runtime identity is invalid")
    return identity
