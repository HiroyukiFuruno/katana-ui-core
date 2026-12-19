from __future__ import annotations
import importlib.util
import tempfile
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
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
