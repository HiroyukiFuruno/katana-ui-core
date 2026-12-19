from __future__ import annotations
import hashlib
import json
import subprocess
import time
from pathlib import Path
from .container_environment import (
    clone_seed,
    container_environment,
    container_pid,
    physical_line_signature,
    run_verifier,
    write_json,
)
from .context import CPU_LIMIT, MEMORY_LIMIT
from .measure_error import MeasureError, cgroup_dir, cgroup_resources
from .require_fixed_resources import cache_miss_diagnostic, volume_identity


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
