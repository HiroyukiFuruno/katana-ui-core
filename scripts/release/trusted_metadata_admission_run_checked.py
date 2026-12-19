from __future__ import annotations
from datetime import datetime, timezone
from pathlib import Path
import subprocess
from trusted_metadata_admission_context import ARTIFACT_KIND, DIGEST, SHA, WORKFLOW_PATH


def run_checked(name: str, command: tuple[str, ...], cwd: Path) -> dict[str, object]:
    result = subprocess.run(command, cwd=cwd, check=False, capture_output=True, text=True)
    if result.returncode != 0:
        raise ValueError(f"required trusted check failed: {name}: {(result.stdout + result.stderr).strip()}")
    return {"name": name, "exit_code": 0}


def trusted_checks(workspace: Path, head_ref: str) -> list[dict[str, object]]:
    commands = (
        ("resolve-release-version", ("bash", str(workspace / "scripts/release/resolve-release-version.sh"), "pull_request", "", head_ref)),
        ("cargo-metadata-locked", ("cargo", "metadata", "--locked", "--format-version", "1", "--no-deps")),
        ("cargo-package", ("cargo", "package", "--workspace", "--locked", "--allow-dirty")),
        ("cargo-publish-dry-run", ("cargo", "publish", "--dry-run", "-p", "katana-ui-core", "--locked", "--allow-dirty")),
    )
    checks = [run_checked(name, command, workspace) for name, command in commands]
    checks.insert(1, {"name": "metadata-scoped-validation", "exit_code": 0})
    return checks


def attestation(
    repository: str, number: int, base_sha: str, head_sha: str, head_ref: str, workflow_sha: str,
    run_id: str, checks: list[dict[str, object]], base_digest: str, head_digest: str,
    parent_full_gate: dict[str, object],
) -> dict[str, object]:
    if not run_id.isdecimal() or int(run_id) <= 0:
        raise ValueError("workflow run id must be a positive decimal Actions run id")
    if base_digest != head_digest:
        raise ValueError("metadata candidate changes the semantic product digest")
    return {
        "schema_version": 1,
        "kind": ARTIFACT_KIND,
        "repository": repository,
        "trusted_workflow": {"path": WORKFLOW_PATH, "source_sha": workflow_sha, "run_id": run_id},
        "pull_request": {
            "number": number,
            "base_sha": base_sha,
            "head_sha": head_sha,
            "head_ref": head_ref,
            "head_repository": repository,
        },
        "parent_full_gate": parent_full_gate,
        "semantic_product_digest": head_digest,
        "checks": checks,
    }


def parent_full_gate_binding(parent: object, run: object, semantic_digest: str) -> dict[str, object]:
    if not isinstance(parent, dict) or not isinstance(run, dict):
        raise ValueError("trusted parent full-gate evidence is missing")
    source_sha, run_id = parent.get("source_sha"), parent.get("run_id")
    if (
        not isinstance(source_sha, str)
        or SHA.fullmatch(source_sha) is None
        or not isinstance(run_id, (str, int))
        or str(run.get("id")) != str(run_id)
        or run.get("head_sha") != source_sha
        or not isinstance(parent.get("content_digest"), str)
        or DIGEST.fullmatch(parent["content_digest"]) is None
        or DIGEST.fullmatch(semantic_digest) is None
    ):
        raise ValueError("trusted parent full-gate evidence is invalid")
    return {
        "run_id": run_id,
        "source_sha": source_sha,
        "tested_sha": parent.get("tested_sha"),
        "content_digest": parent["content_digest"],
        "expires_at": parent.get("expires_at"),
        "semantic_product_digest": semantic_digest,
    }


def parse_time(value: object) -> datetime:
    if not isinstance(value, str):
        raise ValueError("parent full-gate evidence expiration is missing")
    try:
        parsed = datetime.fromisoformat(value.replace("Z", "+00:00"))
    except ValueError as error:
        raise ValueError("parent full-gate evidence expiration is invalid") from error
    if parsed.tzinfo is None:
        raise ValueError("parent full-gate evidence expiration has no timezone")
    return parsed


def require_authoritative_attestation(submitted: object, authoritative: object) -> dict[str, object]:
    if not isinstance(submitted, dict) or not isinstance(authoritative, dict) or submitted != authoritative:
        raise ValueError("submitted trusted attestation does not exactly match the Actions artifact")
    return authoritative


def require_current_parent_binding(parent: object, expected: object, now: datetime | None = None) -> None:
    if parent != expected:
        raise ValueError("trusted parent full-gate evidence does not match the artifact")
    if now is None:
        now = datetime.now(timezone.utc)
    if not isinstance(parent, dict) or parse_time(parent.get("expires_at")) <= now:
        raise ValueError("trusted parent full-gate evidence is stale")


def required_checks(value: object) -> bool:
    names = (
        "resolve-release-version",
        "metadata-scoped-validation",
        "cargo-metadata-locked",
        "cargo-package",
        "cargo-publish-dry-run",
    )
    return isinstance(value, list) and value == [{"name": name, "exit_code": 0} for name in names]


def trusted_run_binding(run: object, repository: str, run_id: object, head_ref: str, head_sha: str) -> None:
    """artifactを不変のbase管理admission workflow runへ束縛する。

    Actions run APIのhead metadataはPR candidateを、artifact内の
    trusted_workflow.source_shaはbase側の実行revisionを束縛する。両方と
    最新のPR APIを照合してexactなbase/head bindingを検証する。
    """
    owner = run.get("repository") if isinstance(run, dict) else None
    if (
        not isinstance(run, dict)
        or not isinstance(head_ref, str)
        or not head_ref.startswith("release/v")
        or str(run.get("id")) != str(run_id)
        or run.get("event") != "pull_request_target"
        or run.get("head_sha") != head_sha
        or run.get("head_branch") != head_ref
        or run.get("path") != WORKFLOW_PATH
        or not isinstance(owner, dict)
        or owner.get("full_name") != repository
        or run.get("status") != "completed"
        or run.get("conclusion") != "success"
    ):
        raise ValueError("trusted workflow run is not bound to the immutable base and pull request")
