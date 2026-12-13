#!/usr/bin/env python3
"""重い検査の開始前に空き容量と利用可能メモリを確認する。"""

from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

GIB = 1024**3
MEMORY_PER_BUILD_JOB = 2 * GIB
MEMORY_HEADROOM = GIB


def linux_memavailable(meminfo: str) -> int | None:
    match = re.search(r"^MemAvailable:\s*(\d+)\s+kB\s*$", meminfo, re.MULTILINE)
    return int(match.group(1)) * 1024 if match else None


def linux_available_memory(meminfo: str, cgroup: Path) -> int | None:
    available = linux_memavailable(meminfo)
    if available is None:
        return None
    maximum = cgroup / "memory.max"
    current = cgroup / "memory.current"
    if maximum.exists() or current.exists():
        try:
            limit = maximum.read_text().strip()
            used = int(current.read_text().strip())
            if limit != "max":
                stat_file = cgroup / "memory.stat"
                inactive_file = 0
                if stat_file.exists():
                    stat = re.search(r"^inactive_file\s+(\d+)\s*$", stat_file.read_text(), re.MULTILINE)
                    if stat:
                        inactive_file = min(used, int(stat.group(1)))
                available = min(available, max(0, int(limit) - used + inactive_file))
        except (OSError, ValueError):
            return None
    return available


def linux_cgroup_directory(cgroup_text: str) -> Path | None:
    for line in cgroup_text.splitlines():
        fields = line.split(":", 2)
        if len(fields) == 3 and fields[:2] == ["0", ""]:
            relative = Path(fields[2].lstrip("/"))
            if ".." in relative.parts:
                return None
            return Path("/sys/fs/cgroup") / relative
    return None


def linux_hierarchy_available_memory(meminfo: str, directory: Path, root: Path) -> int | None:
    available = linux_memavailable(meminfo)
    if available is None or not directory.is_relative_to(root):
        return None
    while True:
        maximum = directory / "memory.max"
        current = directory / "memory.current"
        if directory == root and not maximum.exists():
            return available
        if not maximum.is_file() or not current.is_file():
            return None
        value = linux_available_memory(meminfo, directory)
        if value is None:
            return None
        available = min(available, value)
        if directory == root:
            return available
        directory = directory.parent


def available_memory() -> int | None:
    if sys.platform.startswith("linux"):
        try:
            directory = linux_cgroup_directory(Path("/proc/self/cgroup").read_text())
            if directory is None:
                return None
            meminfo = Path("/proc/meminfo").read_text()
            return linux_hierarchy_available_memory(meminfo, directory, Path("/sys/fs/cgroup"))
        except OSError:
            return None
    if sys.platform == "darwin":
        try:
            output = subprocess.run(["vm_stat"], text=True, capture_output=True, check=True).stdout
            page_size = int(re.search(r"page size of (\d+) bytes", output).group(1))
            pages = sum(int(value) for value in re.findall(r"^Pages (?:free|inactive|speculative):\s*(\d+)\.", output, re.MULTILINE))
            return pages * page_size if pages else None
        except (OSError, subprocess.CalledProcessError, AttributeError, ValueError):
            return None
    if sys.platform == "win32":
        import ctypes
        from ctypes import wintypes

        class MemoryStatus(ctypes.Structure):
            _fields_ = [("length", wintypes.DWORD), ("load", wintypes.DWORD)] + [
                (name, ctypes.c_ulonglong) for name in (
                    "total_physical", "available_physical", "total_pagefile", "available_pagefile",
                    "total_virtual", "available_virtual", "available_extended_virtual",
                )
            ]

        status = MemoryStatus()
        status.length = ctypes.sizeof(status)
        return status.available_physical if ctypes.windll.kernel32.GlobalMemoryStatusEx(ctypes.byref(status)) else None
    return None


def assess(disk: int | None, disk_required: int, memory: int | None, jobs: int) -> list[str]:
    errors = []
    if disk is None or disk < disk_required:
        errors.append(f"disk: available={disk}, required={disk_required} bytes")
    if jobs < 1:
        errors.append(f"build jobs must be positive: {jobs}")
    elif memory is None or memory < MEMORY_HEADROOM + jobs * MEMORY_PER_BUILD_JOB:
        errors.append(f"memory: available={memory}, required={MEMORY_HEADROOM + jobs * MEMORY_PER_BUILD_JOB} bytes for {jobs} jobs")
    return errors


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--path", type=Path, required=True)
    parser.add_argument("--jobs", type=int, required=True)
    parser.add_argument("--minimum-free-gib", type=int, required=True)
    args = parser.parse_args()
    if args.minimum_free_gib < 1:
        parser.error("minimum free GiB must be positive")
    try:
        disk = shutil.disk_usage(args.path).free
    except OSError:
        disk = None
    memory = available_memory()
    errors = assess(disk, args.minimum_free_gib * GIB, memory, args.jobs)
    print(json.dumps({"path": str(args.path), "disk_free": disk, "memory_available": memory, "jobs": args.jobs, "errors": errors}))
    if errors:
        print("KUC resource admission refused: " + "; ".join(errors), file=sys.stderr)
        print("Stop overlapping heavy work or free regenerable cache, then retry; preserve active targets and evidence.", file=sys.stderr)
        return 75
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
