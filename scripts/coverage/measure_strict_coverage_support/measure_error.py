from __future__ import annotations
import argparse
import os
import subprocess
from pathlib import Path
from typing import Any
from .context import CPU_LIMIT, MEMORY_HEADROOM_BYTES, MEMORY_LIMIT, MEMORY_MAX_BYTES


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
