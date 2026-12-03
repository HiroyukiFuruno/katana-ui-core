#!/usr/bin/env python3
"""Combine source-bound coverage and noncoverage runner evidence safely."""

from __future__ import annotations

import argparse
import importlib.util
import json
import re
import sys
from datetime import datetime, timedelta, timezone
from pathlib import Path
from typing import Any


REPO = Path(__file__).resolve().parents[2]
EVIDENCE_MODULE_PATH = Path(__file__).with_name("verify-reusable-release-evidence.py")
SPEC = importlib.util.spec_from_file_location("verify_reusable_release_evidence", EVIDENCE_MODULE_PATH)
if SPEC is None or SPEC.loader is None:
    raise RuntimeError("could not load reusable release evidence module")
EVIDENCE = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = EVIDENCE
SPEC.loader.exec_module(EVIDENCE)


SCHEMA_VERSION = 1
KIND = "katana-ui-core/split-gate-evidence"
FINAL_SCHEMA_VERSION = EVIDENCE.SCHEMA_VERSION
SHA = re.compile(r"^[0-9a-f]{40,64}$")
COVERAGE_ENVIRONMENT_FIELDS = frozenset(
    {
        "os",
        "arch",
        "rustc",
        "just",
        "cargo_llvm_cov",
        "runner_image_os",
        "runner_image_version",
        "os_release",
        "xvfb_path",
        "ffmpeg_version",
        "native_packages",
        "emoji_font_sha256",
        "mono_font_sha256",
        "coverage_image_runtime_id",
    }
)
NONCOVERAGE_ENVIRONMENT_FIELDS = frozenset({"rustc", "cargo", "just"})
COMMON_ENVIRONMENT_FIELDS = frozenset({"rustc", "just"})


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


def merge(
    repo: Path,
    coverage_path: Path,
    noncoverage_path: Path,
    repository: str,
    run_id: str,
    run_attempt: str,
    source_sha: str,
    tested_sha: str,
    version: str,
    coverage_result: str,
    noncoverage_result: str,
    ttl_hours: int = 24,
) -> dict[str, Any]:
    if ttl_hours <= 0:
        raise ValueError("ttl_hours must be positive")
    coverage = _validate_intermediate(_read(coverage_path), "coverage")
    noncoverage = _validate_intermediate(_read(noncoverage_path), "noncoverage")
    if coverage_result != "success" or noncoverage_result != "success":
        raise ValueError("coverage and noncoverage job results must both be success")
    expected = {
        "repository": _identity(repository, "repository"),
        "run_id": _positive_decimal(run_id, "run_id"),
        "run_attempt": _positive_decimal(run_attempt, "run_attempt"),
        "source_sha": _sha(source_sha, "source_sha"),
        "tested_sha": _sha(tested_sha, "tested_sha"),
        "version": _identity(version, "version"),
    }
    if expected["tested_sha"] != current_checkout_sha(repo):
        raise ValueError("tested SHA does not match the current checkout")
    for key, value in expected.items():
        if coverage.get(key) != value or noncoverage.get(key) != value:
            raise ValueError(f"split gate identity mismatch: {key}")
    if coverage["content_digest"] != noncoverage["content_digest"]:
        raise ValueError("split gate content digest mismatch")
    for key in COMMON_ENVIRONMENT_FIELDS:
        if coverage["environment"].get(key) != noncoverage["environment"].get(key):
            raise ValueError(f"split gate common environment identity mismatch: {key}")
    current_common = common_environment_identity()
    for key in COMMON_ENVIRONMENT_FIELDS:
        if coverage["environment"].get(key) != current_common.get(key):
            raise ValueError(f"merge runner common environment identity mismatch: {key}")
    current_digest = EVIDENCE.content_digest(repo)
    if coverage["content_digest"] != current_digest:
        raise ValueError("split gate content digest does not match current tracked tree")
    current_environment = coverage["environment"]
    now = datetime.now(timezone.utc).replace(microsecond=0)
    return {
        "schema_version": FINAL_SCHEMA_VERSION,
        "issuer": EVIDENCE.TRUSTED_ISSUER,
        "workflow": EVIDENCE.TRUSTED_WORKFLOW,
        "repository": expected["repository"],
        "run_id": expected["run_id"],
        "run_attempt": expected["run_attempt"],
        "source_sha": expected["source_sha"],
        "tested_sha": expected["tested_sha"],
        "version": expected["version"],
        "content_digest": current_digest,
        "environment": current_environment,
        "runner_environments": {
            "coverage": coverage["environment"],
            "noncoverage": noncoverage["environment"],
        },
        "result": "passed",
        "issued_at": now.isoformat().replace("+00:00", "Z"),
        "expires_at": (now + timedelta(hours=ttl_hours)).isoformat().replace("+00:00", "Z"),
    }


def main(arguments: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    subcommands = parser.add_subparsers(dest="command", required=True)
    write = subcommands.add_parser("write")
    write.add_argument("--repo", type=Path, default=REPO)
    write.add_argument("--gate", choices=("coverage", "noncoverage"), required=True)
    write.add_argument("--repository", required=True)
    write.add_argument("--run-id", required=True)
    write.add_argument("--run-attempt", required=True)
    write.add_argument("--source-sha", required=True)
    write.add_argument("--tested-sha", required=True)
    write.add_argument("--version", required=True)
    write.add_argument("--output", type=Path, required=True)
    combine = subcommands.add_parser("merge")
    combine.add_argument("--repo", type=Path, default=REPO)
    combine.add_argument("--coverage", type=Path, required=True)
    combine.add_argument("--noncoverage", type=Path, required=True)
    for name in ("repository", "run-id", "run-attempt", "source-sha", "tested-sha", "version"):
        combine.add_argument(f"--{name}", required=True)
    combine.add_argument("--output", type=Path, required=True)
    combine.add_argument("--coverage-result", required=True, choices=("success", "failure", "skipped", "cancelled"))
    combine.add_argument("--noncoverage-result", required=True, choices=("success", "failure", "skipped", "cancelled"))
    combine.add_argument("--ttl-hours", type=int, default=24)
    args = parser.parse_args(arguments)
    try:
        if args.command == "write":
            payload = intermediate(args.repo.resolve(), args.gate, args.repository, args.run_id, args.run_attempt, args.source_sha, args.tested_sha, args.version)
        else:
            payload = merge(args.repo.resolve(), args.coverage, args.noncoverage, args.repository, args.run_id, args.run_attempt, args.source_sha, args.tested_sha, args.version, args.coverage_result, args.noncoverage_result, args.ttl_hours)
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(json.dumps(payload, indent=2, sort_keys=True) + "\n", encoding="utf-8")
        return 0
    except (OSError, ValueError, KeyError, TypeError) as error:
        print(f"split gate evidence rejected: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
