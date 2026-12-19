from __future__ import annotations
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path
from .context import HIGH_COST_EXECUTABLE_PREFIXES, MEDIUM_COST_EXECUTABLE_PREFIXES
from .runner_error import RunnerError


def run_binary(task: tuple[str, Path, Path], run_root: Path, index: int, test_threads: int) -> tuple[str, Path, int, Path, Path, float]:
    package, exe, manifest_dir = task
    out_dir = run_root / f"{index:03d}_{package}_{re.sub(r'[^A-Za-z0-9_.-]', '-', exe.name)}"
    out_dir.mkdir(parents=True)
    runtime_dir = Path(tempfile.mkdtemp(prefix=f"kuc-xdg-{index}-"))
    os.chmod(runtime_dir, 0o700)
    if len(os.fsencode(runtime_dir / "wayland-0")) + 1 > 108:
        shutil.rmtree(runtime_dir, ignore_errors=True)
        raise RunnerError(f"XDG runtime socket path is too long: {runtime_dir}")
    stdout = out_dir / "stdout.log"
    stderr = out_dir / "stderr.log"
    status = out_dir / "status.json"
    env = os.environ.copy()
    env["XDG_RUNTIME_DIR"] = str(runtime_dir)
    env["KUC_STORYBOOK_MOUSE_TRACE"] = str(out_dir / "storybook-mouse-trace.jsonl")
    started = time.monotonic()
    status.write_text(
        json.dumps(
            {
                "state": "running",
                "package": package,
                "executable": str(exe),
                "test_threads": test_threads,
            }
        )
        + "\n"
    )
    try:
        print(f"run-test-binaries: start package={package} executable={exe}", file=sys.stderr, flush=True)
        with stdout.open("wb") as so, stderr.open("wb") as se:
            proc = subprocess.run(
                [str(exe), "--include-ignored", f"--test-threads={test_threads}"],
                cwd=str(manifest_dir),
                env=env,
                stdout=so,
                stderr=se,
            )
    finally:
        shutil.rmtree(runtime_dir, ignore_errors=True)
    elapsed = time.monotonic() - started
    status.write_text(
        json.dumps(
            {
                "state": "finished",
                "package": package,
                "executable": str(exe),
                "test_threads": test_threads,
                "returncode": proc.returncode,
                "elapsed_seconds": round(elapsed, 2),
            }
        )
        + "\n"
    )
    print(
        f"run-test-binaries: finish package={package} executable={exe} code={proc.returncode} elapsed_seconds={elapsed:.2f}",
        file=sys.stderr,
        flush=True,
    )
    return package, exe, proc.returncode, stdout, stderr, elapsed


def emit_failures(failed: list[tuple[str, Path, int, Path, Path, float]]) -> None:
    for package, exe, code, so, se, _elapsed in failed:
        print(f"FAILED {package} code={code} exe={exe}", file=sys.stderr)
        print("[stdout]", file=sys.stderr)
        if so.exists():
            print(so.read_text(errors="replace"), file=sys.stderr)
        print("[stderr]", file=sys.stderr)
        if se.exists():
            print(se.read_text(errors="replace"), file=sys.stderr)


def schedule_batches(binaries: list[tuple[str, Path, Path]], max_parallel: int) -> list[list[tuple[str, Path, Path]]]:
    # 実測で長い library/native target を最初に開始し、短い egui contract 群が
    # 13分級の Storybook library の開始を遅らせないようにする。
    def cost(task: tuple[str, Path, Path]) -> int:
        name = task[1].name
        if name.startswith(HIGH_COST_EXECUTABLE_PREFIXES):
            return 0
        if name.startswith(MEDIUM_COST_EXECUTABLE_PREFIXES):
            return 1
        return 2

    ordered = sorted(
        enumerate(binaries),
        key=lambda item: (cost(item[1]), item[0]),
    )
    tasks = [binary for _index, binary in ordered]
    return [tasks[offset:offset + max_parallel] for offset in range(0, len(tasks), max_parallel)]


def is_storybook(task: tuple[str, Path, Path]) -> bool:
    return task[0] == "katana-ui-core-storybook"
