from __future__ import annotations
import argparse
import json
import shutil
import subprocess
import sys
from datetime import datetime, timedelta, timezone
from pathlib import Path
from typing import Any
from verify_reusable_release_evidence_context import (
    EMOJI_FONT,
    MONO_FONT,
    NATIVE_PACKAGES,
    SCHEMA_VERSION,
    TRUSTED_HEAD_PREFIX,
    TRUSTED_ISSUER,
    TRUSTED_WORKFLOW,
)
from verify_reusable_release_evidence_utc_now import (
    command,
    content_digest,
    coverage_image_runtime_identity,
    iso,
    os_release_identity,
    package_identity,
    required_command,
    required_environment,
    required_file_digest,
    utc_now,
)


def environment_identity() -> dict[str, str]:
    xvfb_path = shutil.which("Xvfb")
    if xvfb_path is None:
        raise ValueError("release evidence environment identity is missing Xvfb")
    return {
        "os": command("uname", "-s", cwd=Path.cwd()),
        "arch": command("uname", "-m", cwd=Path.cwd()),
        "rustc": command("rustc", "-Vv", cwd=Path.cwd()),
        "just": command("just", "--version", cwd=Path.cwd()),
        "cargo_llvm_cov": command("cargo", "llvm-cov", "--version", cwd=Path.cwd()),
        "runner_image_os": required_environment("ImageOS"),
        "runner_image_version": required_environment("ImageVersion"),
        "os_release": os_release_identity(),
        "xvfb_path": xvfb_path,
        "ffmpeg_version": required_command("ffmpeg", "-version").splitlines()[0],
        "native_packages": ";".join(package_identity(package) for package in NATIVE_PACKAGES),
        "emoji_font_sha256": required_file_digest(EMOJI_FONT),
        "mono_font_sha256": required_file_digest(MONO_FONT),
        "coverage_image_runtime_id": coverage_image_runtime_identity(),
    }


def evidence(repo: Path, source_sha: str, tested_sha: str, run_id: str, repository: str, ttl_hours: int) -> dict[str, Any]:
    now = utc_now()
    return {
        "schema_version": SCHEMA_VERSION,
        "issuer": TRUSTED_ISSUER,
        "workflow": TRUSTED_WORKFLOW,
        "repository": repository,
        "run_id": run_id,
        "source_sha": source_sha,
        "tested_sha": tested_sha,
        "content_digest": content_digest(repo),
        "environment": environment_identity(),
        "result": "passed",
        "issued_at": iso(now),
        "expires_at": iso(now + timedelta(hours=ttl_hours)),
    }


def parse_time(value: object) -> datetime | None:
    if not isinstance(value, str):
        return None
    try:
        return datetime.fromisoformat(value.replace("Z", "+00:00"))
    except ValueError:
        return None


def reuse_failures(candidate: object, source_run: object, digest: str, repository: str, expected_source_sha: str, now: datetime) -> list[str]:
    if not isinstance(candidate, dict):
        return ["release evidence root must be an object"]
    failures: list[str] = []
    for key, expected in (("schema_version", SCHEMA_VERSION), ("issuer", TRUSTED_ISSUER), ("workflow", TRUSTED_WORKFLOW), ("repository", repository), ("result", "passed"), ("content_digest", digest)):
        if candidate.get(key) != expected:
            failures.append(f"release evidence {key} does not match trusted current input")
    expires = parse_time(candidate.get("expires_at"))
    if expires is None or expires <= now:
        failures.append("release evidence is missing or expired")
    if not isinstance(source_run, dict):
        return failures + ["release evidence source run is missing"]
    if str(source_run.get("id")) != str(candidate.get("run_id")):
        failures.append("release evidence run id does not match GitHub source run")
    if source_run.get("event") != "pull_request" or not str(source_run.get("head_branch", "")).startswith(TRUSTED_HEAD_PREFIX) or source_run.get("status") != "completed" or source_run.get("conclusion") != "success":
        failures.append("release evidence source run is not a successful release PR workflow")
    if source_run.get("repository", {}).get("full_name") != repository:
        failures.append("release evidence source run repository is untrusted")
    if source_run.get("head_sha") != candidate.get("source_sha"):
        failures.append("release evidence source SHA does not match GitHub source run")
    if candidate.get("source_sha") != expected_source_sha:
        failures.append("release evidence source SHA does not match the merged PR head")
    if not isinstance(candidate.get("tested_sha"), str) or not candidate["tested_sha"]:
        failures.append("release evidence tested synthetic merge SHA is missing")
    # Actions Runs REST はrefなしのrepository内workflow pathを返す。source SHAは
    # 上で独立検証済みなので、ここでは信頼済みworkflow pathとの完全一致だけを許可する。
    path = source_run.get("path")
    if path != TRUSTED_WORKFLOW:
        failures.append("release evidence source workflow is untrusted")
    return failures


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", type=Path, default=Path.cwd())
    parser.add_argument("--write", type=Path)
    parser.add_argument("--candidate", type=Path)
    parser.add_argument("--source-run", type=Path)
    parser.add_argument("--source-sha")
    parser.add_argument("--tested-sha")
    parser.add_argument("--run-id")
    parser.add_argument("--repository", required=True)
    parser.add_argument("--expected-source-sha")
    parser.add_argument("--ttl-hours", type=int, default=24)
    args = parser.parse_args()
    try:
        if args.write:
            if not args.source_sha or not args.tested_sha or not args.run_id or args.ttl_hours <= 0:
                raise ValueError("--write requires --source-sha, --tested-sha, --run-id, and positive --ttl-hours")
            payload = evidence(args.repo.resolve(), args.source_sha, args.tested_sha, args.run_id, args.repository, args.ttl_hours)
            args.write.parent.mkdir(parents=True, exist_ok=True)
            args.write.write_text(json.dumps(payload, indent=2, sort_keys=True) + "\n", encoding="utf-8")
            print(f"release evidence recorded: run={args.run_id} digest={payload['content_digest']}")
            return 0
        if not args.candidate or not args.source_run or not args.expected_source_sha:
            raise ValueError("--candidate, --source-run, and --expected-source-sha are required to verify reuse")
        candidate = json.loads(args.candidate.read_text(encoding="utf-8"))
        source_run = json.loads(args.source_run.read_text(encoding="utf-8"))
        failures = reuse_failures(
            candidate,
            source_run,
            content_digest(args.repo.resolve()),
            args.repository,
            args.expected_source_sha,
            utc_now(),
        )
        if failures:
            print("release evidence reuse rejected: " + "; ".join(failures), file=sys.stderr)
            return 1
        assert isinstance(candidate, dict)
        print(f"release evidence reuse verified: reason=identical-trusted-ci-input run={candidate['run_id']} digest={candidate['content_digest']}")
        return 0
    except (OSError, ValueError, subprocess.CalledProcessError, json.JSONDecodeError) as error:
        print(f"release evidence reuse rejected: {error}", file=sys.stderr)
        return 1
