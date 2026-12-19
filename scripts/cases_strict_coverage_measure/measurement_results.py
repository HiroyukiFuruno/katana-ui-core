from __future__ import annotations
from .context import signature


def check_measurement_results(measure, complete):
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
