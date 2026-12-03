#!/usr/bin/env python3
"""Static, no-Docker checks for the staged v0.7.2 measurement conduit."""

from __future__ import annotations

import importlib.util
import tempfile
import unittest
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

with tempfile.TemporaryDirectory() as temporary:
    lcov = Path(temporary) / "coverage.lcov"
    lcov.write_text(
        "SF:src/lib.rs\nDA:10,1\nDA:11,2\nLF:2\nLH:2\nFNF:1\nFNH:1\nend_of_record\n",
        encoding="utf-8",
    )
    signature = measure.physical_line_signature(lcov)
assert signature["physical_lines"] == [
    {"source": "src/lib.rs", "line": 10},
    {"source": "src/lib.rs", "line": 11},
]
assert signature["da_count"] == 2 and signature["zero_da_count"] == 0

def unavailable_verifier(*_args, **_kwargs):
    raise OSError("verifier unavailable")

verifier_failure = measure.run_verifier(Path("missing-verifier"), Path("missing-report"), [], unavailable_verifier)
assert verifier_failure["exit_code"] is None and verifier_failure["error"] == "verifier unavailable"
assert measure.cache_miss_diagnostic("", "failed to download crate foo") == "registry cache miss or offline resolution failure"
assert measure.cache_miss_diagnostic("all dependencies are cached", "") is None
with tempfile.TemporaryDirectory() as temporary:
    validation_root = Path(temporary)
    assert measure.registry_offline_validation_log(validation_root) == validation_root / "registry-offline-validation.log"
assert measure.container_environment([{
    "HostConfig": {"NetworkMode": "none"},
    "Config": {"Env": ["CARGO_NET_OFFLINE=true"]},
}]) == {"network_mode": "none", "cargo_net_offline": True}
assert measure.container_environment([{
    "HostConfig": {"NetworkMode": "bridge"},
    "Config": {"Env": []},
}]) == {"network_mode": "bridge", "cargo_net_offline": False}
assert measure.require_isolated_environment({"network_mode": "none", "cargo_net_offline": True})["network_mode"] == "none"
for invalid_environment in (
    {"network_mode": "bridge", "cargo_net_offline": True},
    {"network_mode": "none", "cargo_net_offline": False},
    {"network_mode": "none"},
):
    try:
        measure.require_isolated_environment(invalid_environment)
    except measure.MeasureError:
        pass
    else:
        raise AssertionError("accepted an unisolated or non-offline measurement environment")
with tempfile.TemporaryDirectory() as temporary:
    cgroup = Path(temporary)
    (cgroup / "memory.max").write_text("123", encoding="utf-8")
    (cgroup / "memory.events").write_text("malformed", encoding="utf-8")
    resources = measure.cgroup_resources(cgroup)
assert resources["read_error"] and "invalid cgroup metric" in resources["read_error"]
assert resources["memory_max"] == 123

result = {
    "exit_code": 0,
    "strict_assertions": [
        {"script": "json", "exit_code": 0},
        {"script": "lcov", "exit_code": 0},
    ],
    "coverage_totals": complete,
    "strict_state": "passed: fixture",
    "registry_seed_identity": "seed",
    "registry_after_identity": "seed",
    "physical_line_signature": signature,
    "source_sha": "a" * 40,
    "environment": {
        "docker_image_identity": "runtime-v1:sha256:" + "b" * 64,
        "cpu_limit": measure.CPU_LIMIT,
        "memory_limit": measure.MEMORY_LIMIT,
        "memory_swap_limit": measure.MEMORY_LIMIT,
        "network_mode": "none",
        "cargo_net_offline": True,
    },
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
assert measure.compare(different_totals, [2, 4], 1) == [{
    "kind": "json_totals_diverged",
    "totals": [
        {"functions": {"count": 3, "covered": 3}, "lines": {"count": 5, "covered": 5}},
        {"functions": {"count": 3, "covered": 3}, "lines": {"count": 5, "covered": 4}},
    ],
}]
region_only_difference = [
    {**result, "global_test_threads": 2, "coverage_totals": {**complete, "regions": {"count": 4, "covered": 4}}},
    {**result, "global_test_threads": 4, "coverage_totals": {**complete, "regions": {"count": 5, "covered": 4}}},
]
assert measure.compare(region_only_difference, [2, 4], 1) == [{
    "kind": "json_totals_diverged",
    "totals": [
        {**complete, "regions": {"count": 4, "covered": 4}},
        {**complete, "regions": {"count": 5, "covered": 4}},
    ],
}]
summary = measure.stdout_summary({
    "schema": "fixture",
    "source_sha": "a" * 40,
    "comparison": {"state": "passed"},
    "results": [{**result, "coverage_summary": {"large": "not-for-stdout"}}],
})
assert summary["results"] == [{
    "replicate": None,
    "global_test_threads": None,
    "exit_code": 0,
    "elapsed_seconds": None,
    "coverage_totals": complete,
    "physical_line_count": 2,
    "physical_line_sha256": signature["sha256"],
    "memory_peak": 2,
    "memory_events": {"oom": 0, "oom_kill": 0},
}]
assert "physical_lines" not in str(summary) and "not-for-stdout" not in str(summary)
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
for incorrect in (
    {**baseline_candidate[1], "source_sha": "c" * 40},
    {**baseline_candidate[1], "environment": {"runtime": "other"}},
    {**baseline_candidate[1], "physical_line_signature": {**signature, "zero_da_count": 1}},
    {**baseline_candidate[1], "physical_line_signature": {**signature, "physical_lines": []}},
    {**baseline_candidate[1], "physical_line_signature": {**signature, "physical_lines": [{"source": "src/lib.rs", "line": 99}]}},
    {**baseline_candidate[1], "resources": {"after": {**baseline_candidate[1]["resources"]["after"], "memory_peak": None}}},
    {**baseline_candidate[1], "environment": {**baseline_candidate[1]["environment"], "network_mode": "bridge"}},
    {**baseline_candidate[1], "environment": {**baseline_candidate[1]["environment"], "cargo_net_offline": False}},
    {**baseline_candidate[1], "environment": {"docker_image_identity": "runtime-v1:sha256:" + "b" * 64}},
):
    try:
        measure.compare([baseline_candidate[0], incorrect], [2, 4], 1)
    except measure.MeasureError:
        pass
    else:
        raise AssertionError("accepted invalid source, environment, or physical DA evidence")

workflow = WORKFLOW.read_text(encoding="utf-8")


class SerialBaselineWorkflowContractTests(unittest.TestCase):
    def test_manual_mode_and_coverage_mode_are_separate(self):
        self.assertIn("workflow_dispatch:", workflow)
        self.assertIn("default: coverage", workflow)
        self.assertIn("- serial-release", workflow)
        self.assertIn("github.event_name == 'workflow_dispatch' && inputs.mode == 'serial-release'", workflow)
        self.assertIn("--settings 2,4", workflow)

    def test_serial_mode_is_source_bound_and_runs_full_release_check(self):
        self.assertIn("runs-on: ubuntu-24.04", workflow)
        self.assertIn("ref: ${{ inputs.source_sha }}", workflow)
        self.assertIn('[[ "${SOURCE_SHA}" =~ ^[0-9a-f]{40}$ ]]', workflow)
        self.assertIn('[[ "${VERSION}" =~ ^v[0-9]+\\.[0-9]+\\.[0-9]+$ ]]', workflow)
        self.assertIn('just VERSION="${VERSION}" release-check', workflow)
        self.assertNotIn("release-check-noncoverage", workflow)

    def test_serial_mode_records_matching_identity_and_fails_closed(self):
        for marker in (
            "CARGO_INCREMENTAL: 0", "CARGO_PROFILE_DEV_DEBUG: line-tables-only",
            "CARGO_PROFILE_TEST_DEBUG: line-tables-only", "COVERAGE_TEST_THREADS: 2",
            "KUC_COVERAGE_EPHEMERAL_CLEANUP: 1",
            "release-preflight-ubuntu-stable-all-features", "install-headless-display.sh --with-ffmpeg",
            '"started_at"', '"ended_at"', '"duration_seconds"', '"exit_code"',
            '"rust_toolchain"', '"cargo_version"', '"just_version"',
            "source_sha and tested_sha differ", "failed to write or validate baseline evidence",
            "Upload serial baseline evidence",
        ):
            self.assertIn(marker, workflow)
        self.assertNotIn("env |", workflow)
        self.assertNotIn("set -x", workflow)


assert "contains(github.event.pull_request.labels.*.name, 'coverage-benchmark')" in workflow
assert "target-*/llvm-cov-target/kuc-coverage-diagnostics/" in workflow
assert "run-*/result.json" in workflow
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
assert '"KUC_COVERAGE_EPHEMERAL_CLEANUP=1"' in tool
assert "clone_seed" in tool and "memory_peak" in tool and "oom_kill" in tool
assert "physical_line_signature" in tool and "json_totals_diagnostics" in tool and "stdout_summary" in tool
assert "run_verifier" in tool and "registry_identity_error" in tool
assert '"--cpus", CPU_LIMIT' in tool
assert '"--memory", MEMORY_LIMIT' in tool
assert '"--memory-swap", MEMORY_LIMIT' in tool
assert '"--network", "none"' in tool
assert '"CARGO_NET_OFFLINE=true"' in tool
assert '"--offline"' in tool
assert measure.CPU_LIMIT == "4.0" and measure.MEMORY_LIMIT == "12g"
assert "runner_capacity()" in tool and "available_cpus" in tool and "mem_available" in tool
assert "MEMORY_HEADROOM_BYTES" in tool and "required_mem_available" in tool
assert "cache_miss_diagnostic" in tool
assert "container_environment" in tool and "HostConfig" in tool and "Config" in tool
assert "require_isolated_environment" in tool
assert "registry_offline_validation_log" in tool
print("v072 measurement static checks passed")

if __name__ == "__main__":
    unittest.main()
