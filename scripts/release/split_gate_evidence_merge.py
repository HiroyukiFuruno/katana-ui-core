from __future__ import annotations
import argparse
import json
import sys
from datetime import datetime, timedelta, timezone
from pathlib import Path
from typing import Any
from split_gate_evidence_context import COMMON_ENVIRONMENT_FIELDS, EVIDENCE, FINAL_SCHEMA_VERSION, REPO
from split_gate_evidence_identity import (
    _identity,
    _positive_decimal,
    _read,
    _sha,
    _validate_intermediate,
    common_environment_identity,
    current_checkout_sha,
    intermediate,
)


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
