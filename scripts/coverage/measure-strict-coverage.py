#!/usr/bin/env python3
from __future__ import annotations
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from measure_strict_coverage_support.container_environment import (
    clone_seed,
    container_environment,
    container_pid,
    physical_line_signature,
    require_json_totals,
    run_verifier,
    write_json,
)
from measure_strict_coverage_support.context import (
    CPU_LIMIT,
    CPU_MAX,
    MEMORY_HEADROOM_BYTES,
    MEMORY_LIMIT,
    MEMORY_MAX_BYTES,
    SHA,
)
from measure_strict_coverage_support.json_totals_diagnostics import (
    compare,
    json_totals_diagnostics,
    require_isolated_environment,
    require_physical_line_signature,
    stdout_summary,
)
from measure_strict_coverage_support.main import main
from measure_strict_coverage_support.measure_error import (
    MeasureError,
    cgroup_dir,
    cgroup_resources,
    command,
    integer,
    key_value_file,
    parse_args,
    parse_meminfo,
    runner_capacity,
    settings,
)
from measure_strict_coverage_support.require_fixed_resources import (
    cache_miss_diagnostic,
    fixed_snapshot,
    image_identity,
    registry_offline_validation_log,
    require_empty,
    require_fixed_resources,
    resource_signature,
    seed_registry,
    volume_identity,
)
from measure_strict_coverage_support.run_setting import run_setting


"""Measure strict coverage with an immutable source and fixed resource limits.

The tools checkout may change, but the
measured source is always a supplied immutable Git SHA.  Each clean run keeps
the source snapshot's Docker entrypoint, all-binary scheduler, exclusive
Storybook phase, instrumented build, and normal 100% JSON/LCOV assertions.
"""

if __name__ == "__main__":
    raise SystemExit(main())
