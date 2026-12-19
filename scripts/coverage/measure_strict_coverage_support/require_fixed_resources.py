from __future__ import annotations
import hashlib
import re
import subprocess
import sys
from pathlib import Path
from .context import CPU_MAX, MEMORY_MAX_BYTES, SHA
from .measure_error import MeasureError, command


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


def cache_miss_diagnostic(stdout: str, stderr: str) -> str | None:
    """元ログを保持したまま offline Cargo の cache miss を分類する。"""
    combined = f"{stdout}\n{stderr}".lower()
    markers = ("failed to download", "no matching package", "could not resolve", "offline")
    return "registry cache miss or offline resolution failure" if any(marker in combined for marker in markers) else None


def registry_offline_validation_log(root: Path) -> Path:
    """seed の offline 検証診断を保存する artifact の実パスを返す。"""
    return root / "registry-offline-validation.log"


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
