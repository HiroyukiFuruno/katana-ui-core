#!/usr/bin/env python3
"""Static, no-Docker checks for the staged v0.7.2 measurement conduit."""

from __future__ import annotations

import importlib.util
from pathlib import Path


ROOT = Path(__file__).resolve().parent.parent
TOOL = ROOT / "scripts/coverage/measure-strict-coverage.py"
WORKFLOW = ROOT / ".github/workflows/coverage-performance-probe.yml"

spec = importlib.util.spec_from_file_location("measure", TOOL)
assert spec and spec.loader
measure = importlib.util.module_from_spec(spec)
spec.loader.exec_module(measure)

assert measure.settings("2,4") == [2, 4]
assert measure.parse_meminfo("MemTotal: 16384 kB\nMemAvailable: 14336 kB\n") == {
    "MemTotal": 16384 * 1024,
    "MemAvailable": 14336 * 1024,
}
for invalid in ("2", "4,2,6", "2,3"):
    try:
        measure.settings(invalid)
    except measure.MeasureError:
        pass
    else:
        raise AssertionError(f"accepted invalid budget set: {invalid}")

complete = {
    "functions": {"count": 3, "covered": 3},
    "lines": {"count": 5, "covered": 5},
}
assert measure.require_json_totals(complete) == complete
for incomplete in (
    {"functions": {"count": 3, "covered": 2}, "lines": {"count": 5, "covered": 5}},
):
    try:
        measure.require_json_totals(incomplete)
    except measure.MeasureError:
        pass
    else:
        raise AssertionError("accepted incomplete JSON function totals")
assert measure.require_json_totals(
    {"functions": {"count": 3, "covered": 3}, "lines": {"count": 5, "covered": 4}}
) == {"functions": {"count": 3, "covered": 3}, "lines": {"count": 5, "covered": 4}}
for invalid in (
    {"functions": {"count": 0, "covered": 0}, "lines": {"count": 5, "covered": 5}},
    {"functions": {"count": 3, "covered": 4}, "lines": {"count": 5, "covered": 5}},
    {"functions": {"count": True, "covered": True}, "lines": {"count": 5, "covered": 5}},
):
    try:
        measure.require_json_totals(invalid)
    except measure.MeasureError:
        pass
    else:
        raise AssertionError("accepted invalid JSON totals")

result = {
    "exit_code": 0,
    "strict_assertions": ["json ok", "lcov ok"],
    "coverage_totals": complete,
    "strict_state": "passed: fixture",
    "registry_seed_identity": "seed",
    "registry_after_identity": "seed",
    "resources": {
        "after": {
            "cpu_max": measure.CPU_MAX,
            "cpu_stat": {"usage_usec": 1},
            "cpuset_cpus": "0-1",
            "cpuset_cpus_effective": "0-1",
            "memory_max": measure.MEMORY_MAX_BYTES,
            "memory_current": 1,
            "memory_peak": 2,
            "memory_swap_max": 0,
            "memory_events": {"oom": 0, "oom_kill": 0},
        }
    },
}
baseline_candidate = [
    {**result, "global_test_threads": value}
    for value in (2, 4)
]
measure.compare(baseline_candidate, [2, 4], 1)
crossed = [{**result, "global_test_threads": value} for value in (2, 4, 4, 2)]
measure.compare(crossed, [2, 4], 2)
different_totals = [{**result, "global_test_threads": 2}, {**result, "global_test_threads": 4, "coverage_totals": {
    "functions": {"count": 3, "covered": 3}, "lines": {"count": 5, "covered": 4}
}}]
try:
    measure.compare(different_totals, [2, 4], 1)
except measure.MeasureError:
    pass
else:
    raise AssertionError("accepted differing JSON totals between settings")
try:
    measure.compare(baseline_candidate[:-1], [2, 4], 1)
except measure.MeasureError:
    pass
else:
    raise AssertionError("accepted a missing crossed repeat")
for incorrect in (
    {
        **baseline_candidate[1],
        "resources": {
            "after": {
                **baseline_candidate[1]["resources"]["after"],
                "memory_events": {"oom": 1, "oom_kill": 0},
            }
        },
    },
    {
        **baseline_candidate[1],
        "resources": {
            "after": {
                **baseline_candidate[1]["resources"]["after"],
                "cpuset_cpus_effective": "2-3",
            }
        },
    },
):
    try:
        measure.compare([baseline_candidate[0], incorrect], [2, 4], 1)
    except measure.MeasureError:
        pass
    else:
        raise AssertionError("accepted invalid resource-equivalence result")

workflow = WORKFLOW.read_text(encoding="utf-8")
assert "contains(github.event.pull_request.labels.*.name, 'coverage-benchmark')" in workflow
assert "target-*/llvm-cov-target/kuc-coverage-diagnostics/" in workflow
coverage_script = (ROOT / "scripts/run-strict-coverage.sh").read_text(encoding="utf-8")
assert 'tee "${coverage_diagnostics_dir}/kuc-workspace-coverage-missing-lines.txt"' in coverage_script
assert "python3 scripts/coverage/measure-strict-coverage.py" in workflow
assert "tmp/v072_strict_coverage_measure.py" not in workflow.split("run: |", 1)[1]
assert 'git fetch --no-tags origin "${source_sha}"' in workflow
assert '--replicates 1' in workflow
tool = TOOL.read_text(encoding="utf-8")
assert "assert-strict-coverage-json.py" in tool
assert "assert-strict-coverage-lcov.py" in tool
assert "--validate-profile" in tool
assert "clone_seed" in tool and "memory_peak" in tool and "oom_kill" in tool
assert '"--cpus", CPU_LIMIT' in tool
assert '"--memory", MEMORY_LIMIT' in tool
assert '"--memory-swap", MEMORY_LIMIT' in tool
assert measure.CPU_LIMIT == "4.0" and measure.MEMORY_LIMIT == "12g"
assert "runner_capacity()" in tool and "available_cpus" in tool and "mem_available" in tool
assert "MEMORY_HEADROOM_BYTES" in tool and "required_mem_available" in tool
print("v072 measurement static checks passed")
