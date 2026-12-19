from __future__ import annotations
import json
import os
import shutil
import sys
import tempfile
import time
from pathlib import Path
from .context import ALLOWED_PACKAGES, MAX_SUPPORTED_PARALLEL_BINARIES
from .run_binary import schedule_batches
from .run_suite import parse_max_active, run_case, write_binary


def self_test() -> int:
    root = Path(tempfile.mkdtemp(prefix="kuc-run-test-binaries-"))
    try:
        script = Path(__file__).resolve().parents[1] / "run-test-binaries.py"
        md = root / "metadata.json"
        ids, dirs = {}, {}
        for i, name in enumerate(ALLOWED_PACKAGES):
            d = root / f"pkg{i:02d}"
            d.mkdir()
            (d / "Cargo.toml").write_text("[package]\nname='x'\nversion='0.1.0'\n")
            ids[name] = f"pkg-{i}"
            dirs[name] = d
        md.write_text(json.dumps({"packages": [{"id": ids[n], "name": n, "manifest_path": str(dirs[n] / "Cargo.toml")} for n in ALLOWED_PACKAGES]}))
        def exe(name: str, file: str, body: str) -> str:
            p = dirs[name] / file
            write_binary(p, body)
            return str(p)
        ok = {}
        for i, name in enumerate(ALLOWED_PACKAGES):
            ok[name] = exe(name, f"ok-{i}.py", "print('ok')")
        fail = exe(ALLOWED_PACKAGES[1], "fail.py", "import sys;print('bad', file=sys.stderr); sys.exit(1)")
        event_start = "import os,time\nfrom pathlib import Path\nn=__file__\nf=os.getenv('KUC_SELFTEST_EVENT_FILE')\nif f: open(f,'a',encoding='utf-8').write(f'{time.time()}\\t{n}\\tstart\\n')\n"
        event_end = "if f: open(f,'a',encoding='utf-8').write(f'{time.time()}\\t{n}\\tend\\n')\n"
        refill_marker = "Path(os.environ['KUC_SELFTEST_REFILL_MARKER'])"
        slow_0 = exe(
            ALLOWED_PACKAGES[0],
            "slow-0.py",
            event_start
            + f"marker={refill_marker}\ndeadline=time.monotonic()+2\nwhile not marker.exists() and time.monotonic()<deadline: time.sleep(0.01)\n"
            + event_end,
        )
        storybook_1 = exe(
            ALLOWED_PACKAGES[1],
            "slow-1.py",
            event_start + "time.sleep(0.1)\n" + event_end,
        )
        storybook_1b = exe(
            ALLOWED_PACKAGES[1],
            "slow-1b.py",
            event_start + "time.sleep(0.1)\n" + event_end,
        )
        slow_2 = exe(
            ALLOWED_PACKAGES[2],
            "slow-2.py",
            event_start + "time.sleep(0.05)\n" + event_end,
        )
        light = exe(
            ALLOWED_PACKAGES[0],
            "light.py",
            event_start + f"{refill_marker}.touch()\n" + event_end,
        )
        def write_artifact(items: list[tuple[str, str]]) -> Path:
            p = root / f"artifact-{time.time_ns()}.json"
            p.write_text("".join(json.dumps({"reason": "compiler-artifact", "package_id": ids[n], "executable": e, "profile": {"test": True}}) + "\n" for n, e in items))
            return p
        normal = run_case(script, write_artifact([(n, ok[n]) for n in ALLOWED_PACKAGES]), md, root / "normal", {"LLVM_PROFILE_FILE": "cov-%p-%m.profraw"})
        if normal.returncode != 0 or not normal.stdout:
            print("self-test failed: normal", file=sys.stderr)
            return 1
        m = json.loads(normal.stdout.splitlines()[-1])
        if m.get("total") != len(ALLOWED_PACKAGES):
            print("self-test failed: manifest", file=sys.stderr)
            return 1
        normal_statuses = [
            json.loads(path.read_text())
            for path in (root / "normal").glob("run-*/*/status.json")
        ]
        if len(normal_statuses) != len(ALLOWED_PACKAGES) or any(
            status.get("state") != "finished" or status.get("returncode") != 0
            for status in normal_statuses
        ):
            print("self-test failed: execution status", file=sys.stderr)
            return 1
        for status in normal_statuses:
            expected_threads = 2 if status["package"] == "katana-ui-core-storybook" else 1
            if status["test_threads"] != expected_threads:
                print("self-test failed: isolated phase thread budget", file=sys.stderr)
                return 1
        bad_file = root / "bad-json.json"
        bad_file.write_text("{")
        bad = run_case(script, bad_file, md, root / "bad-json", {"LLVM_PROFILE_FILE": "cov-%p-%m.profraw"})
        if bad.returncode == 0 or "artifact JSON invalid" not in (bad.stdout or ""):
            print("self-test failed: malformed artifact", file=sys.stderr)
            return 1
        bind_target_exe = dirs[ALLOWED_PACKAGES[0]] / "bind-target.py"
        bind_target_exe.write_text("#!/usr/bin/env python3\nprint('bind target')\n")
        bind_target_child = dirs[ALLOWED_PACKAGES[0]] / "bind-target-child.py"
        bind_target_child.write_text("#!/usr/bin/env python3\nprint('bind target child')\n")
        bind_target_items = [
            (name, str(bind_target_exe) if index == 0 else ok[name])
            for index, name in enumerate(ALLOWED_PACKAGES)
        ]
        bind_target_artifact = write_artifact(bind_target_items)
        with bind_target_artifact.open("a") as artifact_file:
            artifact_file.write(
                json.dumps(
                    {
                        "reason": "compiler-artifact",
                        "package_id": ids[ALLOWED_PACKAGES[0]],
                        "executable": str(bind_target_child),
                        "profile": {"test": False},
                    }
                )
                + "\n"
            )
        bind_target = run_case(
            script,
            bind_target_artifact,
            md,
            root / "bind-target",
            {
                "LLVM_PROFILE_FILE": "cov-%p-%m.profraw",
                "KUC_COVERAGE_BIND_TARGET": "1",
            },
        )
        if (
            bind_target.returncode != 0
            or not os.access(bind_target_exe, os.X_OK)
            or not os.access(bind_target_child, os.X_OK)
        ):
            print("self-test failed: bind target executable repair", file=sys.stderr)
            return 1
        fail_case = [(n, fail if n == ALLOWED_PACKAGES[1] else ok[n]) for n in ALLOWED_PACKAGES]
        f = run_case(script, write_artifact(fail_case), md, root / "fail-log", {"LLVM_PROFILE_FILE": "cov-%p-%m.profraw"})
        if f.returncode != 1 or "bad" not in (f.stdout or ""):
            print("self-test failed: failure log", file=sys.stderr)
            return 1
        event = root / "parallel.log"
        parallel = [
            (ALLOWED_PACKAGES[0], slow_0),
            (ALLOWED_PACKAGES[1], storybook_1),
            (ALLOWED_PACKAGES[2], slow_2),
            (ALLOWED_PACKAGES[1], storybook_1b),
            (ALLOWED_PACKAGES[0], light),
        ]
        par = run_case(
            script,
            write_artifact(parallel),
            md,
            root / "parallel",
            {
                "LLVM_PROFILE_FILE": "cov-%p-%4m.profraw",
                "KUC_SELFTEST_EVENT_FILE": str(event),
                "KUC_SELFTEST_REFILL_MARKER": str(root / "refill.marker"),
            },
        )
        if par.returncode != 0 or parse_max_active(event) != MAX_SUPPORTED_PARALLEL_BINARIES:
            print("self-test failed: parallel", file=sys.stderr)
            return 1
        event_times = {}
        for raw in event.read_text().splitlines():
            timestamp, executable, kind = raw.split("\t")
            event_times[(Path(executable).name, kind)] = float(timestamp)
        storybook_end = max(event_times[(name, "end")] for name in ["slow-1.py", "slow-1b.py"])
        remaining_start = min(event_times[(name, "start")] for name in ["slow-0.py", "slow-2.py", "light.py"])
        if event_times[("slow-1.py", "end")] > event_times[("slow-1b.py", "start")] or storybook_end > remaining_start:
            print("self-test failed: Storybook exclusivity phase", file=sys.stderr)
            return 1
        if event_times[("light.py", "start")] >= event_times[("slow-0.py", "end")]:
            print("self-test failed: continuous refill", file=sys.stderr)
            return 1
        scheduled = schedule_batches([
            (ALLOWED_PACKAGES[0], Path("short"), root),
            (ALLOWED_PACKAGES[1], Path("egui_host_root_facade_contract-heavy"), root),
            (ALLOWED_PACKAGES[2], Path("katana_ui_core_storybook-heavy"), root),
            (ALLOWED_PACKAGES[0], Path("katana_ui_core-heavy"), root),
            (ALLOWED_PACKAGES[0], Path("native_window_contract-heavy"), root),
        ], MAX_SUPPORTED_PARALLEL_BINARIES)
        if [task[1].name for task in scheduled[0]] != ["katana_ui_core_storybook-heavy", "katana_ui_core-heavy"]:
            print("self-test failed: long-running schedule", file=sys.stderr)
            return 1
        for index, (package, executable) in enumerate(parallel):
            statuses = list((root / "parallel").glob(f"run-*/{index:03d}_{package}_{Path(executable).name}/status.json"))
            if len(statuses) != 1:
                print("self-test failed: stable binary index", file=sys.stderr)
                return 1
        if len(event_times) != len(parallel) * 2:
            print("self-test failed: all-target execution", file=sys.stderr)
            return 1
        print("self-test passed: 4/4")
        return 0
    finally:
        shutil.rmtree(root, ignore_errors=True)
