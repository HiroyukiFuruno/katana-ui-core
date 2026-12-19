from __future__ import annotations
import importlib.util
import io
import json
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
from typing import Any
import zipfile
from trusted_metadata_admission_context import ARTIFACT_NAME, METADATA_PATHS, SHA


def git(repo: Path, *args: str, text: bool = False) -> str | bytes:
    return subprocess.check_output(("git", "--no-replace-objects", "-C", str(repo), *args), text=text)


def commit(repo: Path, value: str, label: str) -> str:
    resolved = git(repo, "rev-parse", "--verify", f"{value}^{{commit}}", text=True).strip()
    if SHA.fullmatch(resolved) is None:
        raise ValueError(f"{label} must resolve to an immutable commit")
    return resolved


def load_module(filename: str, name: str) -> Any:
    path = Path(__file__).with_name(filename)
    spec = importlib.util.spec_from_file_location(name, path)
    if spec is None or spec.loader is None:
        raise ValueError(f"trusted verifier is unavailable: {filename}")
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


def gh_json(endpoint: str) -> object:
    result = subprocess.run(("gh", "api", endpoint), check=True, capture_output=True, text=True, encoding="utf-8")
    return json.loads(result.stdout)


def api_run(repository: str, run_id: str) -> dict[str, object]:
    if not run_id.isdecimal() or int(run_id) <= 0:
        raise ValueError("workflow run id must be a positive decimal Actions run id")
    value = gh_json(f"repos/{repository}/actions/runs/{run_id}")
    if not isinstance(value, dict):
        raise ValueError("GitHub API workflow run response is malformed")
    return value


def unexpired_artifact_id(value: object, name: str) -> int:
    artifacts = value.get("artifacts") if isinstance(value, dict) else None
    matches = [item for item in artifacts if isinstance(item, dict) and item.get("name") == name and item.get("expired") is False] if isinstance(artifacts, list) else []
    if len(matches) != 1 or not isinstance(matches[0].get("id"), int):
        raise ValueError(f"exactly one non-expired {name} artifact is required")
    return matches[0]["id"]


def authoritative_attestation(repository: str, run_id: str) -> dict[str, object]:
    artifact_id = unexpired_artifact_id(gh_json(f"repos/{repository}/actions/runs/{run_id}/artifacts"), ARTIFACT_NAME)
    with tempfile.TemporaryDirectory(prefix="kuc-trusted-attestation-") as directory:
        archive = Path(directory) / "attestation.zip"
        with archive.open("wb") as output:
            subprocess.run(("gh", "api", f"repos/{repository}/actions/artifacts/{artifact_id}/zip"), check=True, stdout=output)
        with zipfile.ZipFile(archive) as bundle:
            members = [member for member in bundle.namelist() if Path(member).name == "metadata-attestation.json" and not member.endswith("/")]
            if len(members) != 1:
                raise ValueError("trusted attestation artifact must contain exactly one metadata-attestation.json")
            value = json.loads(bundle.read(members[0]).decode("utf-8"))
    if not isinstance(value, dict):
        raise ValueError("trusted attestation artifact root must be an object")
    return value


def pull_request(repository: str, number: int) -> dict[str, object]:
    if number <= 0:
        raise ValueError("pull request number must be positive")
    value = gh_json(f"repos/{repository}/pulls/{number}")
    if not isinstance(value, dict):
        raise ValueError("GitHub API pull request response is malformed")
    return value


def pull_request_identity(
    value: object, repository: str, number: int, base_sha: str, head_sha: str, head_ref: str,
) -> None:
    if not isinstance(value, dict):
        raise ValueError("GitHub API pull request response is malformed")
    base, head = value.get("base"), value.get("head")
    head_repo = head.get("repo") if isinstance(head, dict) else None
    if (
        value.get("number") != number
        or not isinstance(base, dict)
        or base.get("ref") != "master"
        or base.get("sha") != base_sha
        or not isinstance(head, dict)
        or head.get("sha") != head_sha
        or head.get("ref") != head_ref
        or not isinstance(head_repo, dict)
        or head_repo.get("full_name") != repository
    ):
        raise ValueError("pull request identity does not match immutable admission inputs")


def ensure_head_available(repo: Path, head_sha: str) -> None:
    if SHA.fullmatch(head_sha) is None:
        raise ValueError("pull request head SHA is invalid")
    present = subprocess.run(
        ("git", "--no-replace-objects", "-C", str(repo), "cat-file", "-e", f"{head_sha}^{{commit}}"),
        check=False,
        capture_output=True,
    )
    if present.returncode == 0:
        return
    fetched = subprocess.run(
        ("git", "--no-replace-objects", "-C", str(repo), "fetch", "--no-tags", "origin", head_sha),
        check=False,
        capture_output=True,
    )
    if fetched.returncode != 0:
        raise ValueError("pull request head commit is unavailable")
    commit(repo, head_sha, "pull request head SHA")


def safe_extract_base_tree(repo: Path, base_sha: str, destination: Path) -> None:
    archive = git(repo, "archive", "--format=tar", base_sha)
    assert isinstance(archive, bytes)
    with tarfile.open(fileobj=io.BytesIO(archive), mode="r:") as bundle:
        for member in bundle.getmembers():
            path = Path(member.name)
            if path.is_absolute() or ".." in path.parts or not (member.isfile() or member.isdir()):
                raise ValueError("base archive contains an unsafe entry")
        bundle.extractall(destination, filter="data")


def materialize_candidate_metadata(repo: Path, base_sha: str, head_sha: str, destination: Path) -> None:
    safe_extract_base_tree(repo, base_sha, destination)
    for path in METADATA_PATHS:
        source = git(repo, "show", f"{head_sha}:{path}")
        assert isinstance(source, bytes)
        target = destination / path
        if not target.is_file():
            raise ValueError(f"base archive is missing required metadata path: {path}")
        target.write_bytes(source)


def changed_paths(evidence: Any, repo: Path, base_sha: str, head_sha: str) -> frozenset[str]:
    base = evidence.tree_blobs(repo, base_sha)
    head = evidence.tree_blobs(repo, head_sha)
    return frozenset(path for path in set(base) | set(head) if base.get(path) != head.get(path))


def write_output(path: Path, applicable: bool, reason: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(
        f"metadata_applicable={'true' if applicable else 'false'}\nmetadata_reason={reason}\n",
        encoding="utf-8",
    )
