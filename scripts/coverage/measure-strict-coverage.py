#!/usr/bin/env python3
"""Measure strict coverage with an immutable source and fixed resource limits.

The tools checkout may change, but the
measured source is always a supplied immutable Git SHA.  Each clean run keeps
the source snapshot's Docker entrypoint, all-binary scheduler, exclusive
Storybook phase, instrumented build, and normal 100% JSON/LCOV assertions.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path
from typing import Any


SHA = re.compile(r"^[0-9a-f]{40}$")
# GitHub-hosted Ubuntu runners provide 4 vCPU / 16 GiB.  Leave 4 GiB of host
# headroom while letting the 2-versus-4 test-thread budget use all runner CPU.
CPU_LIMIT = "4.0"
CPU_MAX = "400000 100000"
MEMORY_LIMIT = "12g"
MEMORY_MAX_BYTES = 12 * 1024 * 1024 * 1024
MEMORY_HEADROOM_BYTES = 1024 * 1024 * 1024


class MeasureError(RuntimeError):
    pass


def command(args: list[str], **kwargs: Any) -> subprocess.CompletedProcess[str]:
    return subprocess.run(args, text=True, check=True, **kwargs)


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source-repo", type=Path, required=True)
    parser.add_argument("--source-sha", required=True)
    parser.add_argument("--work-root", type=Path, required=True)
    parser.add_argument("--build-jobs", type=int, choices=(2, 3), default=2)
    parser.add_argument("--settings", default="2,4")
    parser.add_argument("--replicates", type=int, choices=(1, 2), default=1)
    return parser.parse_args()


def settings(value: str) -> list[int]:
    try:
        parsed = [int(item) for item in value.split(",")]
    except ValueError as error:
        raise MeasureError("--settings must be comma-separated integers") from error
    if sorted(parsed) != [2, 4] or len(set(parsed)) != 2:
        raise MeasureError("--settings must contain exactly the strict global budgets 2,4")
    return parsed


def cgroup_dir(pid: int) -> Path | None:
    try:
        for line in Path(f"/proc/{pid}/cgroup").read_text(encoding="utf-8").splitlines():
            hierarchy, controllers, relative = line.split(":", 2)
            if hierarchy == "0" and controllers == "":
                candidate = Path("/sys/fs/cgroup") / relative.lstrip("/")
                if (candidate / "memory.current").is_file():
                    return candidate
    except (OSError, ValueError):
        return None
    return None


def integer(path: Path) -> int | str | None:
    try:
        value = path.read_text(encoding="utf-8").strip()
    except OSError:
        return None
    return int(value) if value.isdecimal() else value


def key_value_file(path: Path) -> dict[str, int | str] | None:
    try:
        lines = path.read_text(encoding="utf-8").splitlines()
    except OSError:
        return None
    result: dict[str, int | str] = {}
    for line in lines:
        try:
            key, value = line.split(maxsplit=1)
        except ValueError as error:
            raise MeasureError(f"invalid cgroup metric in {path}: {line!r}") from error
        result[key] = int(value) if value.isdecimal() else value
    return result


def cgroup_resources(directory: Path | None) -> dict[str, object]:
    result: dict[str, object] = {
        "cpu_max": None,
        "cpu_stat": None,
        "cpuset_cpus": None,
        "cpuset_cpus_effective": None,
        "memory_max": None,
        "memory_current": None,
        "memory_peak": None,
        "memory_swap_max": None,
        "memory_events": None,
        "read_error": None,
    }
    if directory is None:
        return result
    readers = {
        "cpu_max": lambda: integer(directory / "cpu.max"),
        "cpu_stat": lambda: key_value_file(directory / "cpu.stat"),
        "cpuset_cpus": lambda: (directory / "cpuset.cpus").read_text(encoding="utf-8").strip()
        if (directory / "cpuset.cpus").is_file() else None,
        "cpuset_cpus_effective": lambda: (directory / "cpuset.cpus.effective").read_text(encoding="utf-8").strip()
        if (directory / "cpuset.cpus.effective").is_file() else None,
        "memory_max": lambda: integer(directory / "memory.max"),
        "memory_current": lambda: integer(directory / "memory.current"),
        "memory_peak": lambda: integer(directory / "memory.peak"),
        "memory_swap_max": lambda: integer(directory / "memory.swap.max"),
        "memory_events": lambda: key_value_file(directory / "memory.events"),
    }
    errors: list[str] = []
    for key, reader in readers.items():
        try:
            result[key] = reader()
        except (MeasureError, OSError) as error:
            errors.append(f"{key}: {error}")
    if errors:
        result["read_error"] = "; ".join(errors)
    return result


def parse_meminfo(contents: str) -> dict[str, int]:
    result: dict[str, int] = {}
    for line in contents.splitlines():
        key, separator, values = line.partition(":")
        fields = values.split()
        if separator and len(fields) == 2 and fields[0].isdecimal() and fields[1] == "kB":
            result[key] = int(fields[0]) * 1024
    return result


def runner_capacity() -> dict[str, object]:
    try:
        available_cpus = len(os.sched_getaffinity(0))
    except AttributeError:
        available_cpus = os.cpu_count() or 0
    try:
        meminfo = parse_meminfo(Path("/proc/meminfo").read_text(encoding="utf-8"))
    except OSError:
        meminfo = {}
    mem_total = meminfo.get("MemTotal")
    mem_available = meminfo.get("MemAvailable")
    required_available = MEMORY_MAX_BYTES + MEMORY_HEADROOM_BYTES
    cgroup_limit = integer((cgroup_dir(os.getpid()) or Path("/nonexistent")) / "memory.max")
    if available_cpus < 4:
        raise MeasureError(f"runner needs at least 4 available CPUs, found {available_cpus}")
    if not isinstance(mem_available, int) or mem_available < required_available:
        raise MeasureError("runner needs 12 GiB plus 1 GiB available-memory headroom for the fixed container")
    if isinstance(cgroup_limit, int) and cgroup_limit < required_available:
        raise MeasureError("runner cgroup memory limit is below the container budget plus headroom")
    return {
        "available_cpus": available_cpus,
        "mem_total": mem_total,
        "mem_available": mem_available,
        "required_mem_available": required_available,
        "cgroup_memory_max": cgroup_limit,
        "fixed_container_cpus": CPU_LIMIT,
        "fixed_container_memory": MEMORY_LIMIT,
    }


def require_fixed_resources(resources: dict[str, object]) -> None:
    if resources["cpu_max"] != CPU_MAX:
        raise MeasureError(f"container cpu.max must be fixed at {CPU_MAX}, got {resources['cpu_max']!r}")
    if not isinstance(resources["cpu_stat"], dict):
        raise MeasureError("container cpu.stat is required")
    if not isinstance(resources["cpuset_cpus_effective"], str) or not resources["cpuset_cpus_effective"]:
        raise MeasureError("container cpuset.cpus.effective is required")
    if resources["memory_max"] != MEMORY_MAX_BYTES:
        raise MeasureError(
            f"container memory.max must be fixed at {MEMORY_MAX_BYTES}, got {resources['memory_max']!r}"
        )
    if resources["memory_swap_max"] != 0:
        raise MeasureError("container memory.swap.max must be zero for --memory-swap equal to --memory")
    if not isinstance(resources["memory_peak"], int):
        raise MeasureError("container memory.peak is required")
    events = resources["memory_events"]
    if not isinstance(events, dict) or any(not isinstance(events.get(name), int) for name in ("oom", "oom_kill")):
        raise MeasureError("container memory.events oom and oom_kill are required")


def resource_signature(resources: dict[str, object]) -> tuple[object, object, object, object, object]:
    return (
        resources["cpu_max"],
        resources["cpuset_cpus"],
        resources["cpuset_cpus_effective"],
        resources["memory_max"],
        resources["memory_swap_max"],
    )


def require_empty(path: Path, label: str) -> Path:
    resolved = path.resolve()
    if resolved == Path("/") or resolved.exists():
        raise MeasureError(f"{label} must not already exist: {resolved}")
    resolved.mkdir(parents=True)
    return resolved


def fixed_snapshot(repo: Path, source_sha: str, destination: Path) -> Path:
    if not SHA.fullmatch(source_sha):
        raise MeasureError("--source-sha must be a lowercase 40-character commit SHA")
    command(["git", "-C", str(repo), "cat-file", "-e", f"{source_sha}^{{commit}}"])
    destination.mkdir()
    archive = subprocess.Popen(
        ["git", "-C", str(repo), "archive", "--format=tar", source_sha], stdout=subprocess.PIPE
    )
    assert archive.stdout is not None
    extract = subprocess.run(["tar", "-xf", "-", "-C", str(destination)], stdin=archive.stdout)
    archive.stdout.close()
    if archive.wait() != 0 or extract.returncode != 0:
        raise MeasureError("could not create the immutable source snapshot")
    for required in (
        destination / "scripts/coverage/Dockerfile",
        destination / "scripts/coverage/run-in-container.sh",
        destination / "scripts/run-strict-coverage.sh",
    ):
        if not required.is_file():
            raise MeasureError(f"source snapshot lacks strict coverage input: {required.relative_to(destination)}")
    return destination


def image_identity(image: str, source: Path) -> str:
    inspect = command(["docker", "image", "inspect", image], capture_output=True).stdout
    helper = source / "scripts/coverage/image-runtime-id.py"
    identity = command([sys.executable, str(helper)], input=inspect, capture_output=True).stdout.strip()
    if not re.fullmatch(r"runtime-v1:sha256:[0-9a-f]{64}", identity):
        raise MeasureError("strict Docker image identity is invalid")
    return identity


def volume_identity(image: str, volume: str) -> str:
    digest = command(
        [
            "docker", "run", "--rm", "--volume", f"{volume}:/registry:ro", image,
            "bash", "-o", "pipefail", "-c",
            "cd /registry && find . -type f -print0 | sort -z | xargs -0 -r sha256sum | sha256sum",
        ],
        capture_output=True,
    ).stdout.split()[0]
    if not re.fullmatch(r"[0-9a-f]{64}", digest):
        raise MeasureError("registry seed identity is invalid")
    return digest


def seed_registry(source: Path, image: str, root: Path) -> tuple[str, str]:
    seed = f"kuc-v072-seed-{hashlib.sha256(str(root).encode()).hexdigest()[:16]}"
    command(["docker", "volume", "create", seed], capture_output=True)
    logs = root / "registry-prewarm.log"
    try:
        with logs.open("wb") as output:
            subprocess.run(
                [
                    "docker", "run", "--rm", "--volume", f"{source}:/source:ro",
                    "--volume", f"{seed}:/usr/local/cargo/registry", "--workdir", "/source",
                    image, "cargo", "fetch", "--locked",
                ],
                stdout=output,
                stderr=subprocess.STDOUT,
                check=True,
            )
        # オンライン取得後にネットワークなしの取得を行い、計測前に不足を検出する。
        offline_fetch = subprocess.run(
            [
                "docker", "run", "--rm", "--network", "none",
                "--volume", f"{source}:/source:ro",
                "--volume", f"{seed}:/usr/local/cargo/registry",
                "--workdir", "/source", "--env", "CARGO_NET_OFFLINE=true",
                image, "cargo", "fetch", "--locked", "--offline",
            ],
            text=True,
            capture_output=True,
        )
        registry_offline_validation_log(root).write_text(
            f"exit_code={offline_fetch.returncode}\n{offline_fetch.stdout}{offline_fetch.stderr}",
            encoding="utf-8",
        )
        if offline_fetch.returncode != 0:
            diagnostic = cache_miss_diagnostic(offline_fetch.stdout, offline_fetch.stderr)
            detail = diagnostic or "offline registry validation failed"
            raise MeasureError(f"{detail}: {offline_fetch.stderr.strip()[-1000:]}")
        return seed, volume_identity(image, seed)
    except BaseException:
        subprocess.run(["docker", "volume", "rm", "-f", seed], text=True, capture_output=True)
        raise


def cache_miss_diagnostic(stdout: str, stderr: str) -> str | None:
    """元ログを保持したまま offline Cargo の cache miss を分類する。"""
    combined = f"{stdout}\n{stderr}".lower()
    markers = ("failed to download", "no matching package", "could not resolve", "offline")
    return "registry cache miss or offline resolution failure" if any(marker in combined for marker in markers) else None


def registry_offline_validation_log(root: Path) -> Path:
    """seed の offline 検証診断を保存する artifact の実パスを返す。"""
    return root / "registry-offline-validation.log"


def container_environment(inspect_data: object) -> dict[str, object]:
    """Docker inspect の実値からネットワーク隔離と offline 設定を抽出する。"""
    if not isinstance(inspect_data, list) or not inspect_data or not isinstance(inspect_data[0], dict):
        return {"network_mode": None, "cargo_net_offline": False}
    container = inspect_data[0]
    host = container.get("HostConfig")
    config = container.get("Config")
    mode = host.get("NetworkMode") if isinstance(host, dict) else None
    env = config.get("Env") if isinstance(config, dict) else None
    return {
        "network_mode": mode,
        "cargo_net_offline": isinstance(env, list) and "CARGO_NET_OFFLINE=true" in env,
    }


def clone_seed(image: str, seed: str, identity: str, name: str) -> str:
    volume = f"kuc-v072-registry-{name}"
    command(["docker", "volume", "create", volume], capture_output=True)
    command(
        [
            "docker", "run", "--rm", "--volume", f"{seed}:/seed:ro", "--volume", f"{volume}:/registry",
            image, "bash", "-c", "cp -a /seed/. /registry/",
        ],
        capture_output=True,
    )
    if volume_identity(image, volume) != identity:
        raise MeasureError("independent registry volume differs from the recorded seed")
    return volume


def container_pid(name: str) -> int | None:
    result = subprocess.run(
        ["docker", "inspect", "--format", "{{.State.Pid}}", name], text=True, capture_output=True
    )
    value = result.stdout.strip()
    return int(value) if result.returncode == 0 and value.isdecimal() and value != "0" else None


def require_json_totals(totals: object) -> dict[str, object]:
    if not isinstance(totals, dict):
        raise MeasureError("strict JSON report has no totals")
    for metric in ("functions", "lines"):
        value = totals.get(metric)
        if (
            not isinstance(value, dict)
            or type(value.get("count")) is not int
            or type(value.get("covered")) is not int
            or value["count"] <= 0
            or value["covered"] < 0
            or value["covered"] > value["count"]
            or metric == "functions" and value["covered"] != value["count"]
        ):
            raise MeasureError(f"strict JSON {metric} totals are invalid")
    return totals


def physical_line_signature(lcov: Path) -> dict[str, object]:
    """Return the exact LCOV physical DA set, including malformed input evidence."""
    result: dict[str, object] = {
        "path": str(lcov),
        "state": "missing",
        "physical_lines": [],
        "physical_line_count": 0,
        "da_count": 0,
        "zero_da_count": 0,
        "malformed_da": [],
        "duplicate_physical_lines": [],
        "sha256": None,
    }
    try:
        report = lcov.read_text(encoding="utf-8")
    except OSError as error:
        result["read_error"] = str(error)
        return result

    result["state"] = "captured"
    source: str | None = None
    physical: set[tuple[str, int]] = set()
    malformed: list[str] = []
    duplicates: list[dict[str, object]] = []
    da_count = 0
    zero_da_count = 0
    for raw_line in report.splitlines():
        if raw_line.startswith("SF:"):
            source = raw_line[3:]
            continue
        if not raw_line.startswith("DA:"):
            continue
        da_count += 1
        fields = raw_line[3:].split(",", 2)
        try:
            if source is None or not source or len(fields) not in (2, 3):
                raise ValueError
            line_number = int(fields[0])
            hit_count = int(fields[1])
            if line_number <= 0 or hit_count < 0 or len(fields) == 3 and not fields[2]:
                raise ValueError
        except ValueError:
            malformed.append(raw_line)
            continue
        entry = (source, line_number)
        if entry in physical:
            duplicates.append({"source": source, "line": line_number})
        else:
            physical.add(entry)
        if hit_count == 0:
            zero_da_count += 1
    ordered = [{"source": item[0], "line": item[1]} for item in sorted(physical)]
    serialized = json.dumps(ordered, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
    result.update(
        {
            "physical_lines": ordered,
            "physical_line_count": len(ordered),
            "da_count": da_count,
            "zero_da_count": zero_da_count,
            "malformed_da": malformed,
            "duplicate_physical_lines": duplicates,
            "sha256": hashlib.sha256(serialized).hexdigest(),
        }
    )
    return result


def write_json(path: Path, value: object) -> None:
    path.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def run_verifier(
    verifier: Path, report: Path, verifier_args: list[str], runner: Any = subprocess.run
) -> dict[str, object]:
    try:
        verification = runner(
            [sys.executable, str(verifier), *verifier_args, str(report)], text=True, capture_output=True
        )
    except OSError as error:
        return {
            "script": str(verifier), "exit_code": None, "stdout": "", "stderr": "", "error": str(error),
        }
    return {
        "script": str(verifier),
        "exit_code": verification.returncode,
        "stdout": verification.stdout.strip(),
        "stderr": verification.stderr.strip(),
    }


def run_setting(
    source: Path,
    source_sha: str,
    image: str,
    image_id: str,
    root: Path,
    build_jobs: int,
    total_threads: int,
    replicate: int,
    seed_volume: str,
    seed_identity: str,
) -> dict[str, object]:
    label = f"global-threads-{total_threads}-replicate-{replicate}"
    target = root / f"target-{label}"
    target.mkdir()
    logs = root / f"run-{label}"
    logs.mkdir()
    name = f"kuc-v072-coverage-{hashlib.sha256(str(root).encode()).hexdigest()[:12]}-{total_threads}-{replicate}"
    registry = clone_seed(image, seed_volume, seed_identity, name)
    run = [
        "docker", "run", "--name", name, "--network", "none",
        "--cpus", CPU_LIMIT,
        "--memory", MEMORY_LIMIT,
        "--memory-swap", MEMORY_LIMIT,
        "--volume", f"{source}:/source:ro",
        "--volume", f"{target}:/tmp/kuc-target",
        "--volume", f"{logs}:/measurement-control",
        "--volume", f"{registry}:/usr/local/cargo/registry",
        "--workdir", "/source",
        "--env", f"CARGO_BUILD_JOBS={build_jobs}",
        "--env", "CARGO_INCREMENTAL=0",
        "--env", "CARGO_NET_OFFLINE=true",
        "--env", "CARGO_TARGET_DIR=/tmp/kuc-target",
        "--env", f"COVERAGE_TEST_THREADS={total_threads}",
        "--env", "KUC_COVERAGE_REUSE=0",
        "--env", "KUC_COVERAGE_EPHEMERAL_CLEANUP=1",
        "--env", "KUC_COVERAGE_BIND_TARGET=1",
        "--env", "KUC_COVERAGE_RUNTIME=container",
        "--env", f"KUC_COVERAGE_IMAGE_ID={image_id}",
        image,
        "bash", "-c", (
            "bash scripts/coverage/run-in-container.sh; status=$?; "
            "printf '%s' \"$status\" > /measurement-control/exit; "
            "while [ ! -e /measurement-control/release ]; do sleep 1; done; exit \"$status\""
        ),
    ]
    started = time.monotonic()
    peak_current: int | None = None
    observed: Path | None = None
    before: dict[str, object] = cgroup_resources(None)
    try:
        with (logs / "stdout.log").open("wb") as stdout, (logs / "stderr.log").open("wb") as stderr:
            process = subprocess.Popen(run, stdout=stdout, stderr=stderr)
            after = cgroup_resources(None)
            while process.poll() is None:
                pid = container_pid(name)
                if pid is not None:
                    observed = cgroup_dir(pid)
                    metrics = cgroup_resources(observed)
                    if isinstance(metrics["memory_current"], int):
                        peak_current = max(peak_current or 0, metrics["memory_current"])
                    if before["memory_current"] is None:
                        before = metrics
                    if (logs / "exit").is_file():
                        after = metrics
                if (logs / "exit").is_file():
                    (logs / "release").touch()
                time.sleep(0.2)
            exit_code = process.wait()
            elapsed_seconds = round(time.monotonic() - started, 3)
        inspect = subprocess.run(["docker", "inspect", name], text=True, capture_output=True)
    finally:
        subprocess.run(["docker", "rm", "-f", name], text=True, capture_output=True)
    registry_after: str | None = None
    registry_error: str | None = None
    try:
        registry_after = volume_identity(image, registry)
    except (MeasureError, OSError, subprocess.CalledProcessError) as error:
        registry_error = str(error)
    finally:
        subprocess.run(["docker", "volume", "rm", "-f", registry], text=True, capture_output=True)
    summary = target / "kuc-workspace-coverage-summary.json"
    lcov = target / "kuc-workspace-coverage.lcov"
    strict_state = target / "kuc-workspace-coverage-profile-v3.sha256.strict-state"
    checks: list[dict[str, object]] = []
    if exit_code == 0:
        for verifier, report, verifier_args in (
            (source / "scripts/assert-strict-coverage-json.py", summary, ["--validate-profile"]),
            (source / "scripts/assert-strict-coverage-lcov.py", lcov, []),
        ):
            assertion = run_verifier(verifier, report, verifier_args)
            assertion["script"] = str(verifier.relative_to(source))
            checks.append(assertion)
    coverage: object = None
    summary_error: str | None = None
    if summary.is_file():
        try:
            coverage = json.loads(summary.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as error:
            summary_error = str(error)
    totals = coverage.get("data", [{}])[0].get("totals") if isinstance(coverage, dict) else None
    result = {
        "replicate": replicate,
        "global_test_threads": total_threads,
        "strict_parallel_binaries": 2,
        "strict_threads_per_binary": total_threads // 2,
        "source_snapshot": str(source),
        "target": str(target),
        "exit_code": exit_code,
        "elapsed_seconds": elapsed_seconds,
        "strict_assertions": checks,
        "coverage_summary": coverage,
        "coverage_summary_error": summary_error,
        "coverage_totals": totals,
        "physical_line_signature": physical_line_signature(lcov),
        "lcov_sha256": hashlib.sha256(lcov.read_bytes()).hexdigest() if lcov.is_file() else None,
        "strict_state": strict_state.read_text(encoding="utf-8").strip() if strict_state.is_file() else None,
        "resources": {
            "cgroup": str(observed) if observed else None,
            "before": before,
            "after": after,
            "sampled_peak_current": peak_current,
            "docker_inspect": json.loads(inspect.stdout) if inspect.returncode == 0 else None,
        },
        "registry_seed_identity": seed_identity,
        "registry_after_identity": registry_after,
        "registry_identity_error": registry_error,
        "cache_miss_diagnostic": cache_miss_diagnostic(
            (logs / "stdout.log").read_text(encoding="utf-8", errors="replace")
            if (logs / "stdout.log").is_file() else "",
            (logs / "stderr.log").read_text(encoding="utf-8", errors="replace")
            if (logs / "stderr.log").is_file() else "",
        ),
        "stdout": str(logs / "stdout.log"),
        "stderr": str(logs / "stderr.log"),
        "source_sha": source_sha,
        "environment": {
            "docker_image_identity": image_id,
            "cpu_limit": CPU_LIMIT,
            "memory_limit": MEMORY_LIMIT,
            "memory_swap_limit": MEMORY_LIMIT,
            **container_environment(json.loads(inspect.stdout) if inspect.returncode == 0 else None),
        },
    }
    write_json(logs / "result.json", result)
    return result


def json_totals_diagnostics(totals: list[dict[str, object]]) -> list[dict[str, object]]:
    """Keep all llvm-cov total differences as diagnostics, not acceptance gates."""
    if all(total == totals[0] for total in totals[1:]):
        return []
    return [{"kind": "json_totals_diverged", "totals": totals}]


def require_physical_line_signature(result: dict[str, object]) -> tuple[tuple[str, int], ...]:
    signature = result.get("physical_line_signature")
    if not isinstance(signature, dict) or signature.get("state") != "captured":
        raise MeasureError("physical LCOV line signature is missing")
    if type(signature.get("da_count")) is not int or signature["da_count"] <= 0:
        raise MeasureError("physical LCOV has no DA records")
    if type(signature.get("zero_da_count")) is not int or signature["zero_da_count"] != 0:
        raise MeasureError("physical LCOV contains zero-hit DA records")
    if signature.get("malformed_da") or signature.get("duplicate_physical_lines"):
        raise MeasureError("physical LCOV DA records are invalid")
    lines = signature.get("physical_lines")
    if not isinstance(lines, list) or not lines:
        raise MeasureError("physical LCOV line set is missing")
    physical: list[tuple[str, int]] = []
    for entry in lines:
        if not isinstance(entry, dict) or not isinstance(entry.get("source"), str) or type(entry.get("line")) is not int:
            raise MeasureError("physical LCOV line signature is invalid")
        physical.append((entry["source"], entry["line"]))
    return tuple(physical)


def require_isolated_environment(environment: object) -> dict[str, object]:
    """ネットワーク隔離と Cargo offline の実測証跡を必須にする。"""
    if not isinstance(environment, dict):
        raise MeasureError("measurement environment is missing")
    if environment.get("network_mode") != "none":
        raise MeasureError("measurement network is not isolated")
    if environment.get("cargo_net_offline") is not True:
        raise MeasureError("Cargo offline mode was not applied")
    return environment


def compare(results: list[dict[str, object]], expected_settings: list[int], replicates: int) -> list[dict[str, object]]:
    if len(results) != len(expected_settings) * replicates:
        raise MeasureError("measurement did not perform the requested crossed repeats")
    if any(result["exit_code"] != 0 for result in results):
        raise MeasureError("a clean strict coverage setting failed")
    if any(
        not isinstance(result["strict_assertions"], list)
        or len(result["strict_assertions"]) != 2
        or any(not isinstance(check, dict) or check.get("exit_code") != 0 for check in result["strict_assertions"])
        for result in results
    ):
        raise MeasureError("normal JSON and LCOV strict assertions did not both run")
    totals = [require_json_totals(result["coverage_totals"]) for result in results]
    physical_sets = [require_physical_line_signature(result) for result in results]
    if any(physical != physical_sets[0] for physical in physical_sets[1:]):
        raise MeasureError("physical LCOV (SF,line) sets differ between settings")
    if any(not isinstance(result["strict_state"], str) or not result["strict_state"].startswith("passed:") for result in results):
        raise MeasureError("strict coverage did not record a passed full-workspace profile")
    source_shas = {result.get("source_sha") for result in results}
    if len(source_shas) != 1 or not next(iter(source_shas), None):
        raise MeasureError("measurement source SHA is missing or differs between settings")
    environments = [require_isolated_environment(result.get("environment")) for result in results]
    if any(environment != environments[0] for environment in environments[1:]):
        raise MeasureError("measurement environment differs between settings")
    for setting in expected_settings:
        matching = [result for result in results if result["global_test_threads"] == setting]
        if len(matching) != replicates:
            raise MeasureError(f"global test budget {setting} did not receive every crossed repeat")
    seed_identities = {result["registry_seed_identity"] for result in results}
    if len(seed_identities) != 1 or any(
        result["registry_after_identity"] != result["registry_seed_identity"] for result in results
    ):
        raise MeasureError("registry cache diverged from the recorded independent seed")
    resources = [result["resources"] for result in results]
    if not all(isinstance(resource, dict) for resource in resources):
        raise MeasureError("container resource metrics are missing")
    afters = [resource["after"] for resource in resources]
    if not all(isinstance(after, dict) for after in afters):
        raise MeasureError("container resource metrics are incomplete")
    signatures = [resource_signature(after) for after in afters]
    if any(signature != signatures[0] for signature in signatures[1:]):
        raise MeasureError("CPU/memory quota or cpuset differs between measurements")
    for after in afters:
        require_fixed_resources(after)
        events = after["memory_events"]
        assert isinstance(events, dict)  # narrowed by require_fixed_resources
        if events["oom"] != 0 or events["oom_kill"] != 0:
            raise MeasureError("measurement recorded cgroup OOM activity")
    return json_totals_diagnostics(totals)


def stdout_summary(report: dict[str, object]) -> dict[str, object]:
    """Avoid streaming the physical LCOV set and full coverage summaries to CI logs."""
    results = report.get("results")
    concise_results: list[dict[str, object]] = []
    if isinstance(results, list):
        for result in results:
            if not isinstance(result, dict):
                continue
            signature = result.get("physical_line_signature")
            resources = result.get("resources")
            after = resources.get("after") if isinstance(resources, dict) else None
            concise_results.append(
                {
                    "replicate": result.get("replicate"),
                    "global_test_threads": result.get("global_test_threads"),
                    "exit_code": result.get("exit_code"),
                    "elapsed_seconds": result.get("elapsed_seconds"),
                    "coverage_totals": result.get("coverage_totals"),
                    "physical_line_count": signature.get("physical_line_count") if isinstance(signature, dict) else None,
                    "physical_line_sha256": signature.get("sha256") if isinstance(signature, dict) else None,
                    "memory_peak": after.get("memory_peak") if isinstance(after, dict) else None,
                    "memory_events": after.get("memory_events") if isinstance(after, dict) else None,
                }
            )
    return {
        "schema": report.get("schema"),
        "source_sha": report.get("source_sha"),
        "comparison": report.get("comparison"),
        "results": concise_results,
    }


def main() -> int:
    args = parse_args()
    root: Path | None = None
    report: dict[str, object] = {
        "schema": "kuc-v072-strict-coverage-measure-v2",
        "source_sha": args.source_sha,
        "results": [],
        "registry_offline_validation_log": None,
        "comparison": {"state": "not_started"},
    }
    try:
        if sys.platform != "linux":
            raise MeasureError("run this measurement on Linux so container cgroup-v2 metrics are comparable")
        if shutil.which("docker") is None:
            raise MeasureError("Docker is required")
        capacity = runner_capacity()
        source_repo = args.source_repo.resolve()
        root = require_empty(args.work_root, "--work-root")
        # seed 検証の失敗時も comparison.json から診断ログへ辿れるようにする。
        report["registry_offline_validation_log"] = str(registry_offline_validation_log(root))
        source = fixed_snapshot(source_repo, args.source_sha, root / "source")
        image = f"kuc-v072-strict-coverage-{args.source_sha[:12]}"
        command(["docker", "build", "--tag", image, "--file", str(source / "scripts/coverage/Dockerfile"), str(source / "scripts/coverage")])
        image_id = image_identity(image, source)
        values = settings(args.settings)
        seed, seed_identity = seed_registry(source, image, root)
        try:
            # Default is one baseline/candidate pair; repeats cross order only when requested.
            order = values if args.replicates == 1 else values + list(reversed(values))
            results = [
                run_setting(source, args.source_sha, image, image_id, root, args.build_jobs, value, index, seed, seed_identity)
                for index, value in enumerate(order, start=1)
            ]
        finally:
            subprocess.run(["docker", "volume", "rm", "-f", seed], text=True, capture_output=True)
        report.update({
            "docker_image": image,
            "docker_image_identity": image_id,
            "build_jobs": args.build_jobs,
            "runner_capacity": capacity,
            "registry_seed_identity": seed_identity,
            "schedule": order,
            "results": results,
            "comparison": {"state": "pending"},
        })
        # Persist all run evidence before evaluating equivalence, including failures.
        write_json(root / "comparison.json", report)
        try:
            report["comparison"] = {"state": "passed", "diagnostics": compare(results, values, args.replicates)}
        except MeasureError as error:
            report["comparison"] = {"state": "failed", "error": str(error)}
            write_json(root / "comparison.json", report)
            raise
        write_json(root / "comparison.json", report)
        print(json.dumps(stdout_summary(report), sort_keys=True))
        return 0
    except (MeasureError, OSError, subprocess.CalledProcessError, json.JSONDecodeError) as error:
        if root is not None:
            report["comparison"] = {"state": "failed", "error": str(error)}
            write_json(root / "comparison.json", report)
        print(f"strict coverage measurement refused: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
