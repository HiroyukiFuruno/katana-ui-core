from __future__ import annotations
import json
from pathlib import Path
from typing import Any
from split_gate_evidence_context import (
    COVERAGE_ENVIRONMENT_FIELDS,
    EVIDENCE,
    KIND,
    NONCOVERAGE_ENVIRONMENT_FIELDS,
    SCHEMA_VERSION,
    SHA,
)


def _identity(value: object, name: str) -> str:
    if not isinstance(value, str) or not value:
        raise ValueError(f"{name} must be a non-empty string")
    return value


def _positive_decimal(value: object, name: str) -> str:
    text = _identity(value, name)
    if not text.isdecimal() or int(text) <= 0:
        raise ValueError(f"{name} must be a positive decimal")
    return text


def _sha(value: object, name: str) -> str:
    text = _identity(value, name)
    if SHA.fullmatch(text) is None:
        raise ValueError(f"{name} must be a hexadecimal commit SHA")
    return text


def noncoverage_environment_identity() -> dict[str, str]:
    """Capture only toolchain identity; noncoverage must not require Docker."""
    return {
        "rustc": EVIDENCE.required_command("rustc", "-Vv"),
        "cargo": EVIDENCE.required_command("cargo", "--version"),
        "just": EVIDENCE.required_command("just", "--version"),
    }


def common_environment_identity() -> dict[str, str]:
    """Capture only values that must agree across independent runners."""
    return {
        "rustc": EVIDENCE.required_command("rustc", "-Vv"),
        "just": EVIDENCE.required_command("just", "--version"),
    }


def current_checkout_sha(repo: Path) -> str:
    return _sha(EVIDENCE.command("git", "rev-parse", "HEAD", cwd=repo), "current checkout SHA")


def intermediate(
    repo: Path,
    gate: str,
    repository: str,
    run_id: str,
    run_attempt: str,
    source_sha: str,
    tested_sha: str,
    version: str,
) -> dict[str, Any]:
    if gate not in {"coverage", "noncoverage"}:
        raise ValueError("gate must be coverage or noncoverage")
    fields = {
        "repository": _identity(repository, "repository"),
        "run_id": _positive_decimal(run_id, "run_id"),
        "run_attempt": _positive_decimal(run_attempt, "run_attempt"),
        "source_sha": _sha(source_sha, "source_sha"),
        "tested_sha": _sha(tested_sha, "tested_sha"),
        "version": _identity(version, "version"),
    }
    if fields["tested_sha"] != current_checkout_sha(repo):
        raise ValueError("tested SHA does not match the current checkout")
    environment = (
        EVIDENCE.environment_identity()
        if gate == "coverage"
        else noncoverage_environment_identity()
    )
    return {
        "schema_version": SCHEMA_VERSION,
        "kind": KIND,
        "gate": gate,
        "result": "success",
        "job_result": "success",
        **fields,
        "content_digest": EVIDENCE.content_digest(repo),
        "environment": environment,
    }


def _read(path: Path) -> dict[str, Any]:
    try:
        value = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise ValueError(f"could not read split gate evidence: {path}") from error
    if not isinstance(value, dict):
        raise ValueError("split gate evidence must be an object")
    return value


def _validate_intermediate(value: object, gate: str) -> dict[str, Any]:
    if not isinstance(value, dict):
        raise ValueError(f"{gate} evidence must be an object")
    if value.get("schema_version") != SCHEMA_VERSION or value.get("kind") != KIND:
        raise ValueError(f"{gate} evidence schema is not the split-gate schema")
    if value.get("gate") != gate or value.get("result") != "success" or value.get("job_result") != "success":
        raise ValueError(f"{gate} evidence is not an explicit success")
    for key in ("repository", "run_id", "run_attempt", "source_sha", "tested_sha", "version", "content_digest", "environment"):
        if key not in value:
            raise ValueError(f"{gate} evidence is missing {key}")
    if not isinstance(value["environment"], dict) or not value["environment"]:
        raise ValueError(f"{gate} evidence environment identity is missing")
    required = COVERAGE_ENVIRONMENT_FIELDS if gate == "coverage" else NONCOVERAGE_ENVIRONMENT_FIELDS
    if not required.issubset(value["environment"].keys()) or any(
        not isinstance(value["environment"].get(key), str) or not value["environment"][key]
        for key in required
    ):
        raise ValueError(f"{gate} evidence environment identity is incomplete")
    return value
