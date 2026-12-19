from __future__ import annotations
import json
import os
import sys
from datetime import datetime, timezone
from pathlib import Path
from tempfile import NamedTemporaryFile
from typing import Any
from verify_release_gate_context import SCHEMA_VERSION, SHA_RE


def utc_now() -> str:
    return datetime.now(timezone.utc).replace(microsecond=0).isoformat().replace("+00:00", "Z")


def elapsed_seconds(started_at: object, finished_at: str) -> int | None:
    if not isinstance(started_at, str):
        return None
    try:
        started = datetime.fromisoformat(started_at.replace("Z", "+00:00"))
        finished = datetime.fromisoformat(finished_at.replace("Z", "+00:00"))
    except ValueError:
        return None
    return max(0, int((finished - started).total_seconds()))


def read_json(path: Path) -> object:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise ValueError(f"could not read JSON manifest {path}: {error}") from error


def write_json(path: Path, payload: dict[str, Any]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    with NamedTemporaryFile("w", encoding="utf-8", dir=path.parent, delete=False) as temporary:
        json.dump(payload, temporary, indent=2, sort_keys=True)
        temporary.write("\n")
        temporary_path = Path(temporary.name)
    os.replace(temporary_path, path)


def manifest_failures(payload: object, expected_sha: str) -> list[str]:
    if not isinstance(payload, dict):
        return ["release gate manifest root must be an object"]
    failures: list[str] = []
    if payload.get("schema_version") != SCHEMA_VERSION:
        failures.append(f"release gate manifest schema_version must be {SCHEMA_VERSION}")
    actual_sha = payload.get("sha")
    if not isinstance(actual_sha, str) or not SHA_RE.fullmatch(actual_sha):
        failures.append("release gate manifest sha is missing or malformed")
    elif actual_sha != expected_sha:
        failures.append(f"release gate manifest sha {actual_sha} does not match expected {expected_sha}")

    threads = payload.get("review_threads")
    if not isinstance(threads, dict):
        failures.append("release gate manifest review_threads is missing")
    else:
        unresolved = threads.get("unresolved")
        if type(unresolved) is not int or unresolved < 0:
            failures.append("release gate manifest review_threads.unresolved must be a non-negative integer")
        elif unresolved != 0:
            failures.append(f"release gate has {unresolved} unresolved review thread(s)")

    preflight = payload.get("preflight")
    if not isinstance(preflight, dict):
        failures.append("release gate manifest preflight is missing")
    else:
        if preflight.get("status") != "passed":
            failures.append("release gate preflight must be passed")
        if preflight.get("sha") != expected_sha:
            failures.append("release gate preflight sha does not match expected sha")
    return failures


def state_failures(payload: object, expected_sha: str) -> list[str]:
    if not isinstance(payload, dict):
        return ["release gate state root must be an object"]
    failures: list[str] = []
    if payload.get("schema_version") != SCHEMA_VERSION:
        failures.append(f"release gate state schema_version must be {SCHEMA_VERSION}")
    if payload.get("sha") != expected_sha:
        failures.append("release gate state sha does not match expected sha")
    if payload.get("phase") != "start":
        failures.append("release gate state must originate from a start phase")
    if payload.get("status") != "started":
        failures.append("release gate state must be started before completion")
    if not isinstance(payload.get("started_at"), str) or not payload["started_at"]:
        failures.append("release gate state started_at is missing")
    return failures


def start_gate(manifest: Path, expected_sha: str, state_output: Path) -> int:
    manifest_payload = read_json(manifest)
    failures = manifest_failures(manifest_payload, expected_sha)
    if failures:
        for failure in failures:
            print(failure, file=sys.stderr)
        return 1
    assert isinstance(manifest_payload, dict)
    state = {
        "schema_version": SCHEMA_VERSION,
        "phase": "start",
        "status": "started",
        "sha": expected_sha,
        "stage": "release-check",
        "review_threads_unresolved": manifest_payload["review_threads"]["unresolved"],
        "preflight_status": manifest_payload["preflight"]["status"],
        "started_at": utc_now(),
    }
    write_json(state_output, state)
    print(
        f"release gate started: sha={expected_sha} stage=release-check "
        f"started_at={state['started_at']} next=run release-check"
    )
    return 0


def complete_gate(state_input: Path, expected_sha: str, result: str, state_output: Path) -> int:
    state = read_json(state_input)
    failures = state_failures(state, expected_sha)
    if failures:
        for failure in failures:
            print(failure, file=sys.stderr)
        return 1
    assert isinstance(state, dict)
    completed = dict(state)
    finished_at = utc_now()
    completed.update({"phase": "complete", "status": result, "finished_at": finished_at})
    duration = elapsed_seconds(completed.get("started_at"), finished_at)
    if duration is None:
        print("release gate state started_at is invalid", file=sys.stderr)
        return 1
    completed["duration_seconds"] = duration
    write_json(state_output, completed)
    next_step = "release may continue" if result == "passed" else "fix failures and rerun for this SHA"
    print(
        f"release gate {result}: sha={expected_sha} stage=release-check "
        f"finished_at={finished_at} duration_seconds={duration} next={next_step}"
    )
    return 0 if result == "passed" else 1
