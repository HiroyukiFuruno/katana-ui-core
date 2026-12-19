from __future__ import annotations
from dataclasses import asdict, dataclass
import hashlib
import json
from pathlib import Path
import re
import subprocess
from native_candidate_artifacts_context import BINARY_NAMES, MANIFEST_NAME, REQUIRED_RUNNERS, SHA_RE


@dataclass(frozen=True)
class CandidateMetadata:
    repository: str
    pr_number: int
    pr_head_sha: str
    tested_sha: str
    run_id: str
    runner: str
    image_os: str
    image_version: str
    target_triple: str
    rustc_version: str
    cargo_version: str


def _command(repo: Path, *args: str) -> str:
    return subprocess.check_output(args, cwd=repo, text=True, encoding="utf-8").strip()


def _sha(value: str, label: str) -> str:
    if not SHA_RE.fullmatch(value):
        raise ValueError(f"{label} is not a commit SHA")
    return value


def _blob(repo: Path, revision: str, relative: str) -> bytes:
    try:
        return subprocess.check_output(("git", "show", f"{revision}:{relative}"), cwd=repo)
    except subprocess.CalledProcessError as error:
        raise ValueError(f"candidate source lacks {relative}") from error


def _tree(repo: Path, revision: str) -> str:
    try:
        return _command(repo, "git", "rev-parse", f"{revision}^{{tree}}")
    except subprocess.CalledProcessError as error:
        raise ValueError(f"cannot resolve tree for {revision}") from error


def _ensure_commit(repo: Path, revision: str) -> None:
    """Make the PR synthetic merge commit available or reject reuse."""
    try:
        _command(repo, "git", "cat-file", "-e", f"{revision}^{{commit}}")
        return
    except subprocess.CalledProcessError:
        pass
    try:
        _command(repo, "git", "fetch", "--no-tags", "origin", revision)
        _command(repo, "git", "cat-file", "-e", f"{revision}^{{commit}}")
    except subprocess.CalledProcessError as error:
        raise ValueError("candidate tested SHA cannot be fetched for tree verification") from error


def _version(cargo_toml: bytes) -> str:
    match = re.search(rb"(?m)^version\s*=\s*\"([^\"]+)\"\s*$", cargo_toml)
    if match is None:
        raise ValueError("Cargo.toml workspace version is missing")
    return match.group(1).decode("utf-8")


def _platform(target_triple: str) -> tuple[str, str, str]:
    parts = target_triple.split("-")
    if len(parts) < 3 or not all(parts):
        raise ValueError("target triple is malformed")
    if "windows" in target_triple:
        platform, suffix = "windows", ".exe"
    elif "apple" in target_triple:
        platform, suffix = "macos", ""
    elif "linux" in target_triple:
        platform, suffix = "linux", ""
    else:
        raise ValueError("target triple has an unsupported OS family")
    return platform, parts[0], suffix


def _candidate_binary_names(target_triple: str) -> tuple[str, ...]:
    _, _, suffix = _platform(target_triple)
    return tuple(name + suffix for name in BINARY_NAMES)


def _digest(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def _write_json(path: Path, value: dict[str, object]) -> None:
    path.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def create_candidate(repo: Path, binary_dir: Path, output: Path, metadata: CandidateMetadata) -> Path:
    """Copy the exact release binaries and bind them to immutable PR CI inputs."""
    repo, binary_dir, output = repo.resolve(), binary_dir.resolve(), output.resolve()
    if metadata.pr_number <= 0 or not metadata.repository or not metadata.run_id:
        raise ValueError("candidate repository, run ID, and positive PR number are required")
    if metadata.runner not in REQUIRED_RUNNERS:
        raise ValueError("candidate runner is not an approved native matrix runner")
    tested_sha = _sha(metadata.tested_sha, "tested SHA")
    pr_head_sha = _sha(metadata.pr_head_sha, "PR head SHA")
    platform, architecture, _ = _platform(metadata.target_triple)
    expected_runner_prefix = {"linux": "ubuntu-", "macos": "macos-", "windows": "windows-"}[platform]
    if not metadata.runner.startswith(expected_runner_prefix):
        raise ValueError("candidate runner OS does not match the target triple")
    if not all((metadata.image_os, metadata.image_version, metadata.rustc_version, metadata.cargo_version)):
        raise ValueError("candidate environment identity is incomplete")
    cargo_toml, cargo_lock = _blob(repo, tested_sha, "Cargo.toml"), _blob(repo, tested_sha, "Cargo.lock")
    output.mkdir(parents=True, exist_ok=False)
    binary_hashes: dict[str, str] = {}
    for name in _candidate_binary_names(metadata.target_triple):
        source = binary_dir / name
        if not source.is_file():
            raise ValueError(f"candidate binary is missing: {name}")
        data = source.read_bytes()
        (output / name).write_bytes(data)
        binary_hashes[name] = _digest(data)
    manifest: dict[str, object] = {
        "schema_version": 1,
        **asdict(metadata),
        "tested_tree": _tree(repo, tested_sha),
        "version": _version(cargo_toml),
        "cargo_toml_sha256": _digest(cargo_toml),
        "cargo_lock_sha256": _digest(cargo_lock),
        "platform": platform,
        "architecture": architecture,
        "binary_sha256": binary_hashes,
    }
    _write_json(output / MANIFEST_NAME, manifest)
    return output


def github_request(endpoint: str, repo: Path) -> dict[str, object]:
    raw = _command(repo, "gh", "api", endpoint)
    value = json.loads(raw)
    if not isinstance(value, dict):
        raise ValueError("GitHub API response is not an object")
    return value


def _read_manifest(candidate: Path) -> dict[str, object]:
    try:
        value = json.loads((candidate / MANIFEST_NAME).read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise ValueError("candidate manifest is unavailable or invalid") from error
    if not isinstance(value, dict) or value.get("schema_version") != 1:
        raise ValueError("candidate manifest schema is unsupported")
    return value
