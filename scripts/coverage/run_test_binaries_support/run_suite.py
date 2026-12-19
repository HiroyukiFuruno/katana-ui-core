from __future__ import annotations
import json
import os
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path
from .context import ALLOWED_PACKAGES
from .run_binary import emit_failures, is_storybook, run_binary, schedule_batches
from .runner_error import fail


def run_suite(binaries: list[tuple[str, Path, Path]], logs_dir: Path, max_parallel: int, test_threads: int) -> int:
    logs_dir.mkdir(parents=True, exist_ok=True)
    run_root = logs_dir / f"run-{time.time_ns()}"
    run_root.mkdir()
    results: list[tuple[str, Path, int, Path, Path, float]] = []
    failed: list[tuple[str, Path, int, Path, Path, float]] = []
    start = time.monotonic()
    ordered = [task for batch in schedule_batches(binaries, max_parallel) for task in batch]
    indexed_ordered = list(enumerate(ordered))
    storybook = [entry for entry in indexed_ordered if is_storybook(entry[1])]
    remaining = [entry for entry in indexed_ordered if not is_storybook(entry[1])]
    # OOM対策のためStorybook binaryは排他phaseで先行し、その後だけ通常parallelを許可する。
    def run_phase(indexed: list[tuple[int, tuple[str, Path, Path]]], workers: int, threads: int) -> bool:
        cursor = 0
        phase_failed = False
        with ThreadPoolExecutor(max_workers=workers) as ex:
            futures = {}
            while cursor < min(workers, len(indexed)):
                index, task = indexed[cursor]
                futures[ex.submit(run_binary, task, run_root, index, threads)] = task
                cursor += 1
            while futures:
                future = next(as_completed(tuple(futures)))
                futures.pop(future)
                try:
                    result = future.result()
                except Exception as error:
                    fail(f"failed to run test binary: {error}")
                results.append(result)
                if result[2] != 0:
                    failed.append(result)
                    phase_failed = True
                if not phase_failed and cursor < len(indexed):
                    index, task = indexed[cursor]
                    futures[ex.submit(run_binary, task, run_root, index, threads)] = task
                    cursor += 1
        return not phase_failed
    # WHY: 排他phaseでは他binary用に確保したスレッドも同じ総予算内で使う。
    isolated_threads = min(12, max_parallel * test_threads)
    storybook_ok = run_phase(storybook, 1, isolated_threads)
    if storybook_ok:
        run_phase(remaining, max_parallel, test_threads)
    elapsed = time.monotonic() - start
    if failed:
        print(f"run-test-binaries: failed {len(failed)} binaries after {elapsed:.2f}s", file=sys.stderr)
        emit_failures(failed)
        return 1
    counts = {name: 0 for name in ALLOWED_PACKAGES}
    for package, _e, _c, so, se, _elapsed in results:
        counts[package] += 1
    manifest = {"total": len(results), "elapsed_sec": round(elapsed, 2), "logs_root": str(run_root), "max_parallel_binaries": max_parallel, "test_threads_per_binary": test_threads, "isolated_test_threads": isolated_threads, "package_counts": counts, "binaries": [{"package": p, "executable": str(e), "elapsed_sec": round(duration, 2), "stdout": str(so), "stderr": str(se)} for p, e, _c, so, se, duration in results]}
    print(json.dumps(manifest))
    return 0


def write_binary(path: Path, body: str) -> None:
    path.write_text("#!/usr/bin/env python3\n" + body)
    path.chmod(0o755)


def parse_max_active(path: Path) -> int:
    if not path.exists():
        return 0
    active = max_active = 0
    for raw in path.read_text().splitlines():
        parts = raw.split("\t")
        if len(parts) != 3:
            continue
        if parts[2] == "start":
            active += 1
            max_active = max(max_active, active)
        elif parts[2] == "end":
            active -= 1
    return max_active


def run_case(script: Path, artifact: Path, metadata: Path, logs: Path, env: dict[str, str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [sys.executable, str(script), "--artifact-json", str(artifact), "--metadata-json", str(metadata), "--logs-dir", str(logs), "--max-parallel-binaries", "2", "--test-threads", "1"],
        env={**os.environ, **env}, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True
    )
