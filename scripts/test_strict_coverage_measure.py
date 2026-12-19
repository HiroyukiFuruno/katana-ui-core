#!/usr/bin/env python3
from __future__ import annotations
from guardrails.python_source import read_support
import unittest
from coverage_source import strict_source
from cases_strict_coverage_measure.context import ROOT, TOOL, WORKFLOW, complete, measure
from cases_strict_coverage_measure.measurement_results import check_measurement_results
from cases_strict_coverage_measure.serial_baseline_workflow_contract_tests import (
    SerialBaselineWorkflowContractTests,
)


"""Static, no-Docker checks for the staged v0.7.2 measurement conduit."""

check_measurement_results(measure, complete)

workflow = WORKFLOW.read_text(encoding="utf-8")

assert "contains(github.event.pull_request.labels.*.name, 'coverage-benchmark')" in workflow

assert "target-*/llvm-cov-target/kuc-coverage-diagnostics/" in workflow

assert "run-*/result.json" in workflow

coverage_script = strict_source(ROOT / "scripts/run-strict-coverage.sh")

assert 'tee "${coverage_diagnostics_dir}/kuc-workspace-coverage-missing-lines.txt"' in coverage_script

assert "python3 scripts/coverage/measure-strict-coverage.py" in workflow

assert "tmp/v072_strict_coverage_measure.py" not in workflow.split("run: |", 1)[1]

assert 'git fetch --no-tags origin "${source_sha}"' in workflow

assert '--replicates 1' in workflow

tool = read_support(TOOL, "measure_strict_coverage_support")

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
