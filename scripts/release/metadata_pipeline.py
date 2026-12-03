#!/usr/bin/env python3
"""Fail-closed evidence pipeline for a metadata-only patch release.

The parent full-gate proof, candidate PR run, and publication tree are each
bound to immutable commits.  Inputs supplied by the caller are locators only;
workflow runs and artifacts are always read back from the GitHub API.
"""

from __future__ import annotations

import argparse
from datetime import datetime, timezone
import hashlib
import importlib.util
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile
from typing import Any
import zipfile


ARTIFACT_NAME = "kuc-release-check-evidence"
METADATA_ARTIFACT_NAME = "kuc-release-metadata-attestation"
PARENT_WORKFLOW = ".github/workflows/release-preflight.yml"
SHA = re.compile(r"^[0-9a-f]{40,64}$")
LOCK_PACKAGES = (
    "katana-ui-core",
    "katana-ui-core-native-ime-evidence",
    "katana-ui-core-storybook",
)
METADATA_ONLY_PATHS = frozenset(("Cargo.toml", "Cargo.lock"))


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


def replace_once(data: bytes, pattern: bytes, replacement: bytes, label: str) -> bytes:
    value, count = re.subn(pattern, replacement, data, flags=re.MULTILINE | re.DOTALL)
    if count != 1:
        raise ValueError(f"cannot normalize exactly one approved version cell: {label}")
    return value


def normalized_blob(path: str, data: bytes) -> bytes:
    token = b"__KUC_METADATA_VERSION__"
    if path == "Cargo.toml":
        data = replace_once(data, rb'(^\[workspace\.package\]\s*\n(?:(?!^\[).)*?^\s*version\s*=\s*")[^"]+(")', rb'\1' + token + rb'\2', "workspace.package.version")
        return replace_once(data, rb'(^\s*katana-ui-core\s*=\s*\{[^\r\n}]*?\bversion\s*=\s*")[^"]+(")', rb'\1' + token + rb'\2', "workspace dependency version")
    if path == "Cargo.lock":
        for package in LOCK_PACKAGES:
            encoded = package.encode("ascii")
            pattern = rb'(^\[\[package\]\]\s*\n(?:(?!^\[\[package\]\]).)*?^\s*name\s*=\s*"' + re.escape(encoded) + rb'"\s*\n(?:(?!^\[\[package\]\]).)*?^\s*version\s*=\s*")[^"]+(")'
            data = replace_once(data, pattern, rb'\1' + token + rb'\2', package)
    return data


def batch_blob_contents(repo: Path, object_ids: list[str]) -> dict[str, bytes]:
    """Read immutable blobs in one Git process while preserving exact bytes."""
    if not object_ids:
        return {}
    result = subprocess.run(
        ("git", "--no-replace-objects", "-C", str(repo), "cat-file", "--batch"),
        input=("\n".join(object_ids) + "\n").encode("ascii"),
        capture_output=True,
        check=True,
    )
    output = result.stdout
    offset = 0
    blobs: dict[str, bytes] = {}
    for object_id in object_ids:
        header_end = output.find(b"\n", offset)
        if header_end < 0:
            raise ValueError("Git batch blob response is truncated")
        header = output[offset:header_end].split()
        offset = header_end + 1
        if len(header) != 3 or header[0].decode("ascii") != object_id or header[1] != b"blob":
            raise ValueError("Git batch blob response is not the requested blob")
        try:
            size = int(header[2])
        except ValueError as error:
            raise ValueError("Git batch blob response has an invalid size") from error
        end = offset + size
        if end >= len(output) or output[end:end + 1] != b"\n":
            raise ValueError("Git batch blob response is truncated")
        blobs[object_id] = output[offset:end]
        offset = end + 1
    if offset != len(output):
        raise ValueError("Git batch blob response has trailing data")
    return blobs


def semantic_digest(repo: Path, revision: str) -> str:
    evidence = load_module("metadata_evidence.py", "kuc_metadata_evidence")
    tree = evidence.tree_blobs(repo, revision)
    contents = batch_blob_contents(repo, [object_id for _, object_id in tree.values()])
    digest = hashlib.sha256()
    for path, (mode, object_id) in sorted(tree.items()):
        raw = contents[object_id]
        digest.update(path.encode("utf-8", "surrogateescape"))
        digest.update(b"\0")
        digest.update(mode.encode("ascii"))
        digest.update(b"\0")
        digest.update(normalized_blob(path, raw))
        digest.update(b"\0")
    return digest.hexdigest()


def checkout_version(repo: Path, revision: str) -> str:
    evidence = load_module("metadata_evidence.py", "kuc_metadata_evidence_version")
    manifest = evidence.load_toml(repo, revision, "Cargo.toml")
    values = [evidence.nested_string(manifest, path, "candidate Cargo.toml") for path in evidence.VERSION_PATHS]
    if len(set(values)) != 1 or evidence.SEMVER.fullmatch(values[0]) is None:
        raise ValueError("candidate Cargo.toml has no single stable workspace version")
    return values[0]


def parent_source_matches_base(repo: Path, source_sha: str, base_sha: str) -> bool:
    """Accept an exact merge tree or the metadata-only transition explicitly allowed."""
    if semantic_digest(repo, source_sha) != semantic_digest(repo, base_sha):
        return False
    evidence = load_module("metadata_evidence.py", "kuc_metadata_evidence_parent_tree")
    if evidence.tree_blobs(repo, source_sha) == evidence.tree_blobs(repo, base_sha):
        return True
    return not evidence.metadata_only_failures(repo, source_sha, base_sha)


def select_unique_parent_proof(
    proofs: tuple[tuple[dict[str, object], dict[str, object]], ...],
) -> tuple[dict[str, object], dict[str, object]]:
    if len(proofs) != 1:
        raise ValueError("exactly one independently verified parent full-gate proof is required")
    return proofs[0]


def parent_evidence(repo: Path, repository: str, base_sha: str, run_id: str | None = None) -> tuple[dict[str, object], dict[str, object]]:
    verifier = load_module("verify-reusable-release-evidence.py", "kuc_reusable_evidence")
    candidate_ids = ((run_id, None),) if run_id is not None else parent_run_ids(repository)
    proofs: list[tuple[dict[str, object], dict[str, object]]] = []
    evidence = load_module("metadata_evidence.py", "kuc_metadata_evidence_parent_scope")
    base_blobs = evidence.tree_blobs(repo, base_sha) if run_id is None else None
    for candidate_id, listed_source_sha in candidate_ids:
        run: dict[str, object] | None = None
        source_sha = listed_source_sha
        if run_id is not None:
            run = api_run(repository, candidate_id)
            source_sha = run.get("head_sha")
        if not isinstance(source_sha, str) or SHA.fullmatch(source_sha) is None:
            if run_id is not None:
                raise ValueError("parent preflight has an invalid source SHA")
            continue
        if not ensure_commit_available(repo, source_sha):
            if run_id is not None:
                raise ValueError("selected parent preflight source commit is unavailable")
            continue
        if run_id is None:
            try:
                source_blobs = evidence.tree_blobs(repo, source_sha)
                assert base_blobs is not None
                changed = {
                    path for path in set(base_blobs) | set(source_blobs)
                    if base_blobs.get(path) != source_blobs.get(path)
                }
            except (OSError, ValueError, subprocess.CalledProcessError):
                continue
            if changed - METADATA_ONLY_PATHS:
                continue
            run = api_run(repository, candidate_id)
            if run.get("head_sha") != source_sha:
                continue
        if run is None:
            raise ValueError("parent preflight run is missing")
        try:
            source_sha = commit(repo, source_sha, "parent preflight source SHA")
            trusted_run(run, repository, source_sha, f"release/v{checkout_version(repo, source_sha)}", successful=True)
        except ValueError:
            if run_id is not None:
                raise
            continue
        try:
            source_matches = parent_source_matches_base(repo, source_sha, base_sha)
        except (OSError, ValueError, subprocess.CalledProcessError):
            if run_id is not None:
                raise
            continue
        if not source_matches:
            if run_id is not None:
                raise ValueError("selected parent preflight source tree does not match --base-sha")
            continue
        artifact = download_parent_evidence(repository, candidate_id)
        failures = verifier.reuse_failures(
            artifact, run, verifier.content_digest_at_revision(repo, source_sha), repository, source_sha, datetime.now(timezone.utc),
        )
        if failures:
            raise ValueError("parent full-gate evidence is rejected: " + "; ".join(failures))
        proofs.append((artifact, run))
    return select_unique_parent_proof(tuple(proofs))


def run_checks(repo: Path, base_sha: str, head_sha: str, head_ref: str) -> list[dict[str, object]]:
    evidence = load_module("metadata_evidence.py", "kuc_metadata_evidence_checks")
    failures = evidence.metadata_only_failures(repo, base_sha, head_sha)
    if failures:
        raise ValueError("metadata-only delta is rejected: " + "; ".join(failures))
    scope = load_module("validation_scope.py", "kuc_validation_scope")
    if scope.scope(repo, base_sha, head_sha) != "release-metadata":
        raise ValueError("metadata-scoped-validation did not classify the candidate as release-metadata")
    version = checkout_version(repo, head_sha)
    commands = (
        ("resolve-release-version", ("bash", "scripts/release/resolve-release-version.sh", "pull_request", "", head_ref)),
        ("release-target-check", (sys.executable, str(Path(evidence.__file__)), "--repo", str(repo), "--base", base_sha, "--candidate", head_sha)),
        ("cargo-metadata-locked", ("cargo", "metadata", "--locked", "--format-version", "1", "--no-deps")),
        ("cargo-package", ("cargo", "package", "--workspace", "--locked", "--allow-dirty")),
        ("cargo-publish-dry-run", ("cargo", "publish", "--dry-run", "-p", "katana-ui-core", "--locked", "--allow-dirty")),
    )
    checks: list[dict[str, object]] = []
    for name, command in commands:
        result = subprocess.run(command, cwd=repo, check=False, capture_output=True, text=True)
        if result.returncode != 0:
            raise ValueError(f"required scoped check failed: {name}: {(result.stdout + result.stderr).strip()}")
        checks.append({"name": name, "exit_code": 0})
    checks.insert(3, {"name": "metadata-scoped-validation", "exit_code": 0})
    if head_ref != f"release/v{version}":
        raise ValueError("candidate branch does not match checked-out Cargo version")
    return checks


def require_publication_tree(repo: Path, head_sha: str, merge_sha: str) -> None:
    head_tree = git(repo, "rev-parse", "--verify", f"{head_sha}^{{tree}}", text=True).strip()
    merge_tree = git(repo, "rev-parse", "--verify", f"{merge_sha}^{{tree}}", text=True).strip()
    if head_tree != merge_tree:
        raise ValueError("publication merge tree does not match the attested PR head")


def require_ancestor(repo: Path, base_sha: str, head_sha: str) -> None:
    result = subprocess.run(
        ("git", "--no-replace-objects", "-C", str(repo), "merge-base", "--is-ancestor", base_sha, head_sha),
        check=False,
        capture_output=True,
    )
    if result.returncode != 0:
        raise ValueError("--base-sha is not an ancestor of --head-sha")


def require_merge_first_parent(repo: Path, base_sha: str, merge_sha: str) -> None:
    parents = git(repo, "rev-list", "--parents", "-n", "1", merge_sha, text=True).strip().split()
    if len(parents) < 2 or parents[1] != base_sha:
        raise ValueError("--base-sha is not the publication merge commit first parent")


def require_attestation_candidate(value: object, repo: Path, base_sha: str, head_sha: str) -> None:
    if not isinstance(value, dict) or not isinstance(value.get("current"), dict):
        raise ValueError("attestation current section is malformed")
    current = value["current"]
    if current.get("base_sha") != base_sha:
        raise ValueError("attestation base does not match --base-sha")
    if current.get("source_sha") != head_sha:
        raise ValueError("attestation current source does not match --head-sha")
    if current.get("candidate_version") != f"v{checkout_version(repo, head_sha)}":
        raise ValueError("attestation candidate version does not match --head-sha")


def attest(args: argparse.Namespace) -> int:
    repo = args.repo.resolve()
    base_sha, head_sha = commit(repo, args.base_sha, "base SHA"), commit(repo, args.head_sha, "head SHA")
    if git(repo, "rev-parse", "HEAD", text=True).strip() != head_sha:
        raise ValueError("current checkout does not equal --head-sha")
    require_ancestor(repo, base_sha, head_sha)
    parent, _ = parent_evidence(repo, args.repository, base_sha, args.parent_run_id)
    checks = run_checks(repo, base_sha, head_sha, args.head_ref)
    current = api_run(args.repository, args.run_id)
    trusted_run(current, args.repository, head_sha, args.head_ref, successful=False)
    attestation = load_module("metadata_attestation.py", "kuc_metadata_attestation")
    value = attestation.build_attestation(parent, semantic_digest(repo, base_sha), head_sha, args.run_id, semantic_digest(repo, head_sha), f"v{checkout_version(repo, head_sha)}", checks)
    current_section = value.get("current")
    if not isinstance(current_section, dict):
        raise ValueError("metadata attestation builder returned an invalid current section")
    current_section["base_sha"] = base_sha
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    return 0


def verify_publication(args: argparse.Namespace) -> int:
    repo = args.repo.resolve()
    base_sha, head_sha = commit(repo, args.base_sha, "base SHA"), commit(repo, args.head_sha, "head SHA")
    merge_sha = commit(repo, args.merge_sha, "merge SHA")
    if git(repo, "rev-parse", "HEAD", text=True).strip() != merge_sha:
        raise ValueError("current checkout does not equal --merge-sha")
    require_ancestor(repo, base_sha, head_sha)
    require_merge_first_parent(repo, base_sha, merge_sha)
    require_publication_tree(repo, head_sha, merge_sha)
    value = json.loads(args.attestation.read_text(encoding="utf-8"))
    if not isinstance(value, dict):
        raise ValueError("attestation root must be an object")
    parent, current = value.get("parent"), value.get("current")
    if not isinstance(parent, dict) or not isinstance(current, dict):
        raise ValueError("attestation is malformed")
    require_attestation_candidate(value, repo, base_sha, head_sha)
    parent_run_id, current_run_id = parent.get("run_id"), current.get("run_id")
    if not isinstance(parent_run_id, (str, int)) or not isinstance(current_run_id, (str, int)):
        raise ValueError("attestation run ids are missing")
    value = require_authoritative_attestation(
        value, authoritative_current_attestation(args.repository, str(current_run_id)),
    )
    parent, current = value["parent"], value["current"]
    assert isinstance(parent, dict) and isinstance(current, dict)
    parent_run_id, current_run_id = parent["run_id"], current["run_id"]
    parent_value, parent_run = parent_evidence(repo, args.repository, base_sha, str(parent_run_id))
    current_run = api_run(args.repository, str(current_run_id))
    verifier = load_module("metadata_attestation.py", "kuc_metadata_attestation_verify")
    reusable = load_module("verify-reusable-release-evidence.py", "kuc_reusable_evidence_verify")
    parent_source = parent_run.get("head_sha")
    if not isinstance(parent_source, str) or SHA.fullmatch(parent_source) is None:
        raise ValueError("verified parent preflight source SHA is missing")
    failures = verifier.verify_attestation(value, parent_value, parent_run, reusable.content_digest_at_revision(repo, parent_source), parent_source, semantic_digest(repo, parent_source), current_run, args.repository, semantic_digest(repo, head_sha), datetime.now(timezone.utc))
    if failures:
        raise ValueError("publication metadata evidence is rejected: " + "; ".join(failures))
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    attest_parser = sub.add_parser("attest")
    attest_parser.add_argument("--repo", type=Path, required=True)
    attest_parser.add_argument("--base-sha", required=True)
    attest_parser.add_argument("--head-sha", required=True)
    attest_parser.add_argument("--head-ref", required=True)
    attest_parser.add_argument("--repository", required=True)
    attest_parser.add_argument("--run-id", required=True)
    attest_parser.add_argument("--parent-run-id")
    attest_parser.add_argument("--output", type=Path, required=True)
    publication_parser = sub.add_parser("verify-publication")
    publication_parser.add_argument("--repo", type=Path, required=True)
    publication_parser.add_argument("--base-sha", required=True)
    publication_parser.add_argument("--head-sha", required=True)
    publication_parser.add_argument("--merge-sha", required=True)
    publication_parser.add_argument("--repository", required=True)
    publication_parser.add_argument("--attestation", type=Path, required=True)
    args = parser.parse_args(argv)
    try:
        return attest(args) if args.command == "attest" else verify_publication(args)
    except (OSError, ValueError, subprocess.CalledProcessError, json.JSONDecodeError, zipfile.BadZipFile) as error:
        print(f"metadata pipeline rejected: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
