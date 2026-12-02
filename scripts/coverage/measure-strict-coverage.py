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
    }
    if directory is None:
        return result
    result.update(
        {
            "cpu_max": integer(directory / "cpu.max"),
            "cpu_stat": key_value_file(directory / "cpu.stat"),
            "cpuset_cpus": (directory / "cpuset.cpus").read_text(encoding="utf-8").strip()
            if (directory / "cpuset.cpus").is_file() else None,
            "cpuset_cpus_effective": (directory / "cpuset.cpus.effective").read_text(encoding="utf-8").strip()
            if (directory / "cpuset.cpus.effective").is_file() else None,
            "memory_max": integer(directory / "memory.max"),
            "memory_current": integer(directory / "memory.current"),
            "memory_peak": integer(directory / "memory.peak"),
            "memory_swap_max": integer(directory / "memory.swap.max"),
            "memory_events": key_value_file(directory / "memory.events"),
        }
    )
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
    return seed, volume_identity(image, seed)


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


def run_setting(
    source: Path,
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
        "docker", "run", "--name", name,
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
        "--env", "CARGO_TARGET_DIR=/tmp/kuc-target",
        "--env", f"COVERAGE_TEST_THREADS={total_threads}",
        "--env", "KUC_COVERAGE_REUSE=0",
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
    try:
        registry_after = volume_identity(image, registry)
    finally:
        subprocess.run(["docker", "volume", "rm", "-f", registry], text=True, capture_output=True)
    if observed is None:
        raise MeasureError("container cgroup-v2 metrics are required for comparison")
    require_fixed_resources(after)
    summary = target / "kuc-workspace-coverage-summary.json"
    lcov = target / "kuc-workspace-coverage.lcov"
    strict_state = target / "kuc-workspace-coverage-profile-v3.sha256.strict-state"
    checks = []
    if exit_code == 0:
        for verifier, report, verifier_args in (
            (source / "scripts/assert-strict-coverage-json.py", summary, ["--validate-profile"]),
            (source / "scripts/assert-strict-coverage-lcov.py", lcov, []),
        ):
            checks.append(command([sys.executable, str(verifier), *verifier_args, str(report)], capture_output=True).stdout.strip())
    coverage = json.loads(summary.read_text(encoding="utf-8")) if summary.is_file() else None
    totals = coverage.get("data", [{}])[0].get("totals") if isinstance(coverage, dict) else None
    if exit_code == 0:
        totals = require_json_totals(totals)
    return {
        "replicate": replicate,
        "global_test_threads": total_threads,
        "strict_parallel_binaries": 2,
        "strict_threads_per_binary": total_threads // 2,
        "source_snapshot": str(source),
        "target": str(target),
        "exit_code": exit_code,
        "elapsed_seconds": elapsed_seconds,
        "strict_assertions": checks,
        "coverage_totals": totals,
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
        "stdout": str(logs / "stdout.log"),
        "stderr": str(logs / "stderr.log"),
    }


def compare(results: list[dict[str, object]], expected_settings: list[int], replicates: int) -> None:
    if len(results) != len(expected_settings) * replicates:
        raise MeasureError("measurement did not perform the requested crossed repeats")
    if any(result["exit_code"] != 0 for result in results):
        raise MeasureError("a clean strict coverage setting failed")
    if any(
        not isinstance(result["strict_assertions"], list) or len(result["strict_assertions"]) != 2
        for result in results
    ):
        raise MeasureError("normal JSON and LCOV strict assertions did not both run")
    totals = [result["coverage_totals"] for result in results]
    if not all(isinstance(total, dict) for total in totals):
        raise MeasureError("strict JSON coverage totals are missing")
    if any(total != totals[0] for total in totals[1:]):
        raise MeasureError("strict coverage totals differ between settings")
    if any(not isinstance(result["strict_state"], str) or not result["strict_state"].startswith("passed:") for result in results):
        raise MeasureError("strict coverage did not record a passed full-workspace profile")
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


def main() -> int:
    args = parse_args()
    try:
        if sys.platform != "linux":
            raise MeasureError("run this measurement on Linux so container cgroup-v2 metrics are comparable")
        if shutil.which("docker") is None:
            raise MeasureError("Docker is required")
        capacity = runner_capacity()
        source_repo = args.source_repo.resolve()
        root = require_empty(args.work_root, "--work-root")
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
                run_setting(source, image, image_id, root, args.build_jobs, value, index, seed, seed_identity)
                for index, value in enumerate(order, start=1)
            ]
        finally:
            subprocess.run(["docker", "volume", "rm", "-f", seed], text=True, capture_output=True)
        compare(results, values, args.replicates)
        report = {
            "schema": "kuc-v072-strict-coverage-measure-v1",
            "source_sha": args.source_sha,
            "docker_image": image,
            "docker_image_identity": image_id,
            "build_jobs": args.build_jobs,
            "runner_capacity": capacity,
            "registry_seed_identity": seed_identity,
            "schedule": order,
            "results": results,
        }
        (root / "comparison.json").write_text(json.dumps(report, indent=2, sort_keys=True) + "\n", encoding="utf-8")
        print(json.dumps(report, sort_keys=True))
        return 0
    except (MeasureError, OSError, subprocess.CalledProcessError, json.JSONDecodeError) as error:
        print(f"strict coverage measurement refused: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
