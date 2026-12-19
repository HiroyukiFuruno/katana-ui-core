from __future__ import annotations
import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import tempfile
from typing import Any
import zipfile
from metadata_pipeline_context import ARTIFACT_NAME, METADATA_ARTIFACT_NAME, PARENT_WORKFLOW, SHA


def load_module(filename: str, name: str) -> Any:
    path = Path(__file__).with_name(filename)
    spec = importlib.util.spec_from_file_location(name, path)
    if spec is None or spec.loader is None:
        raise ValueError(f"required verifier is unavailable: {filename}")
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


def git(repo: Path, *args: str, text: bool = False) -> str | bytes:
    return subprocess.check_output(("git", "--no-replace-objects", "-C", str(repo), *args), text=text)


def commit(repo: Path, value: str, label: str) -> str:
    resolved = git(repo, "rev-parse", "--verify", f"{value}^{{commit}}", text=True).strip()
    if SHA.fullmatch(resolved) is None:
        raise ValueError(f"{label} must resolve to an immutable commit")
    return resolved


def ensure_commit_available(repo: Path, value: str) -> bool:
    """Fetch one immutable candidate object; an unavailable old run is not proof."""
    if SHA.fullmatch(value) is None:
        return False
    available = subprocess.run(
        ("git", "--no-replace-objects", "-C", str(repo), "cat-file", "-e", f"{value}^{{commit}}"),
        check=False,
        capture_output=True,
    )
    if available.returncode == 0:
        return True
    fetched = subprocess.run(
        ("git", "--no-replace-objects", "-C", str(repo), "fetch", "--no-tags", "origin", value),
        check=False,
        capture_output=True,
    )
    if fetched.returncode != 0:
        return False
    return subprocess.run(
        ("git", "--no-replace-objects", "-C", str(repo), "cat-file", "-e", f"{value}^{{commit}}"),
        check=False,
        capture_output=True,
    ).returncode == 0


def gh_json(endpoint: str) -> object:
    result = subprocess.run(("gh", "api", endpoint), check=True, capture_output=True, text=True, encoding="utf-8")
    return json.loads(result.stdout)


def api_run(repository: str, run_id: str) -> dict[str, object]:
    if not run_id.isdecimal() or int(run_id) <= 0:
        raise ValueError("run id must be a positive decimal GitHub Actions run id")
    payload = gh_json(f"repos/{repository}/actions/runs/{run_id}")
    if not isinstance(payload, dict):
        raise ValueError("GitHub API returned a malformed workflow run")
    return payload


def parent_run_ids(repository: str) -> tuple[tuple[str, str], ...]:
    """List successful preflight run and source locators without trusting metadata."""
    result: list[tuple[str, str]] = []
    for page in range(1, 101):
        payload = gh_json(
            f"repos/{repository}/actions/workflows/release-preflight.yml/runs?event=pull_request&status=success&per_page=100&page={page}"
        )
        runs = payload.get("workflow_runs") if isinstance(payload, dict) else None
        if not isinstance(runs, list):
            raise ValueError("GitHub API parent workflow listing is malformed")
        for run in runs:
            if (
                not isinstance(run, dict)
                or not isinstance(run.get("id"), int)
                or run["id"] <= 0
                or not isinstance(run.get("head_sha"), str)
                or SHA.fullmatch(run["head_sha"]) is None
            ):
                raise ValueError("GitHub API parent workflow listing has an invalid run locator")
            result.append((str(run["id"]), run["head_sha"]))
        if len(runs) < 100:
            return tuple(result)
    raise ValueError("GitHub API parent workflow listing exceeded the safe page limit")


def trusted_run(run: object, repository: str, source_sha: str, head_ref: str, *, successful: bool) -> None:
    if not isinstance(run, dict):
        raise ValueError("GitHub API workflow run is missing")
    if run.get("event") != "pull_request" or run.get("head_sha") != source_sha:
        raise ValueError("GitHub API workflow run does not bind the expected PR head")
    if run.get("head_branch") != head_ref or run.get("path") != PARENT_WORKFLOW:
        raise ValueError("GitHub API workflow run has an untrusted branch or workflow")
    owner = run.get("repository")
    if not isinstance(owner, dict) or owner.get("full_name") != repository:
        raise ValueError("GitHub API workflow run has an untrusted repository")
    if successful and (run.get("status") != "completed" or run.get("conclusion") != "success"):
        raise ValueError("GitHub API workflow run is not successful")


def unexpired_artifact_id(payload: object, name: str) -> int:
    artifacts = payload.get("artifacts") if isinstance(payload, dict) else None
    if not isinstance(artifacts, list):
        raise ValueError("GitHub API artifact listing is malformed")
    matches = [item for item in artifacts if isinstance(item, dict) and item.get("name") == name and item.get("expired") is False]
    if len(matches) != 1 or not isinstance(matches[0].get("id"), int):
        raise ValueError(f"exactly one non-expired {name} artifact is required")
    return matches[0]["id"]


def download_run_json_artifact(repository: str, run_id: str, name: str, member_name: str) -> dict[str, object]:
    payload = gh_json(f"repos/{repository}/actions/runs/{run_id}/artifacts")
    artifact_id = unexpired_artifact_id(payload, name)
    with tempfile.TemporaryDirectory(prefix="kuc-parent-evidence-") as directory:
        archive = Path(directory) / "evidence.zip"
        with archive.open("wb") as output:
            subprocess.run(("gh", "api", f"repos/{repository}/actions/artifacts/{artifact_id}/zip"), check=True, stdout=output)
        with zipfile.ZipFile(archive) as bundle:
            members = [item for item in bundle.namelist() if Path(item).name == member_name and not item.endswith("/")]
            if len(members) != 1:
                raise ValueError(f"artifact must contain exactly one {member_name}")
            value = json.loads(bundle.read(members[0]).decode("utf-8"))
    if not isinstance(value, dict):
        raise ValueError("artifact JSON root must be an object")
    return value


def download_parent_evidence(repository: str, run_id: str) -> dict[str, object]:
    return download_run_json_artifact(repository, run_id, ARTIFACT_NAME, "release-evidence.json")


def authoritative_current_attestation(repository: str, run_id: str) -> dict[str, object]:
    value = download_run_json_artifact(repository, run_id, METADATA_ARTIFACT_NAME, "metadata-attestation.json")
    current = value.get("current")
    if not isinstance(current, dict) or str(current.get("run_id")) != run_id:
        raise ValueError("metadata attestation is not bound to its artifact workflow run")
    return value


def require_authoritative_attestation(submitted: object, authoritative: object) -> dict[str, object]:
    if not isinstance(submitted, dict) or not isinstance(authoritative, dict):
        raise ValueError("metadata attestation root must be an object")
    if submitted != authoritative:
        raise ValueError("input attestation does not exactly match the workflow artifact")
    return authoritative
