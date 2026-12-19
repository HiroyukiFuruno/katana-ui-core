from __future__ import annotations
from .container_environment import require_json_totals
from .measure_error import MeasureError
from .require_fixed_resources import require_fixed_resources, resource_signature


def json_totals_diagnostics(totals: list[dict[str, object]]) -> list[dict[str, object]]:
    """Keep all llvm-cov total differences as diagnostics, not acceptance gates."""
    if all(total == totals[0] for total in totals[1:]):
        return []
    return [{"kind": "json_totals_diverged", "totals": totals}]


def require_physical_line_signature(result: dict[str, object]) -> tuple[tuple[str, int], ...]:
    signature = result.get("physical_line_signature")
    if not isinstance(signature, dict) or signature.get("state") != "captured":
        raise MeasureError("physical LCOV line signature is missing")
    if type(signature.get("da_count")) is not int or signature["da_count"] <= 0:
        raise MeasureError("physical LCOV has no DA records")
    if type(signature.get("zero_da_count")) is not int or signature["zero_da_count"] != 0:
        raise MeasureError("physical LCOV contains zero-hit DA records")
    if signature.get("malformed_da") or signature.get("duplicate_physical_lines"):
        raise MeasureError("physical LCOV DA records are invalid")
    lines = signature.get("physical_lines")
    if not isinstance(lines, list) or not lines:
        raise MeasureError("physical LCOV line set is missing")
    physical: list[tuple[str, int]] = []
    for entry in lines:
        if not isinstance(entry, dict) or not isinstance(entry.get("source"), str) or type(entry.get("line")) is not int:
            raise MeasureError("physical LCOV line signature is invalid")
        physical.append((entry["source"], entry["line"]))
    return tuple(physical)


def require_isolated_environment(environment: object) -> dict[str, object]:
    """ネットワーク隔離と Cargo offline の実測証跡を必須にする。"""
    if not isinstance(environment, dict):
        raise MeasureError("measurement environment is missing")
    if environment.get("network_mode") != "none":
        raise MeasureError("measurement network is not isolated")
    if environment.get("cargo_net_offline") is not True:
        raise MeasureError("Cargo offline mode was not applied")
    return environment


def compare(results: list[dict[str, object]], expected_settings: list[int], replicates: int) -> list[dict[str, object]]:
    if len(results) != len(expected_settings) * replicates:
        raise MeasureError("measurement did not perform the requested crossed repeats")
    if any(result["exit_code"] != 0 for result in results):
        raise MeasureError("a clean strict coverage setting failed")
    if any(
        not isinstance(result["strict_assertions"], list)
        or len(result["strict_assertions"]) != 2
        or any(not isinstance(check, dict) or check.get("exit_code") != 0 for check in result["strict_assertions"])
        for result in results
    ):
        raise MeasureError("normal JSON and LCOV strict assertions did not both run")
    totals = [require_json_totals(result["coverage_totals"]) for result in results]
    physical_sets = [require_physical_line_signature(result) for result in results]
    if any(physical != physical_sets[0] for physical in physical_sets[1:]):
        raise MeasureError("physical LCOV (SF,line) sets differ between settings")
    if any(not isinstance(result["strict_state"], str) or not result["strict_state"].startswith("passed:") for result in results):
        raise MeasureError("strict coverage did not record a passed full-workspace profile")
    source_shas = {result.get("source_sha") for result in results}
    if len(source_shas) != 1 or not next(iter(source_shas), None):
        raise MeasureError("measurement source SHA is missing or differs between settings")
    environments = [require_isolated_environment(result.get("environment")) for result in results]
    if any(environment != environments[0] for environment in environments[1:]):
        raise MeasureError("measurement environment differs between settings")
    for setting in expected_settings:
        matching = [result for result in results if result["global_test_threads"] == setting]
        if len(matching) != replicates:
            raise MeasureError(f"global test budget {setting} did not receive every crossed repeat")
    seed_identities = {result["registry_seed_identity"] for result in results}
    if len(seed_identities) != 1 or any(
        result["registry_after_identity"] != result["registry_seed_identity"] for result in results
    ):
        raise MeasureError("registry cache diverged from the recorded independent seed")
    resources = [result["resources"] for result in results]
    if not all(isinstance(resource, dict) for resource in resources):
        raise MeasureError("container resource metrics are missing")
    afters = [resource["after"] for resource in resources]
    if not all(isinstance(after, dict) for after in afters):
        raise MeasureError("container resource metrics are incomplete")
    signatures = [resource_signature(after) for after in afters]
    if any(signature != signatures[0] for signature in signatures[1:]):
        raise MeasureError("CPU/memory quota or cpuset differs between measurements")
    for after in afters:
        require_fixed_resources(after)
        events = after["memory_events"]
        assert isinstance(events, dict)  # narrowed by require_fixed_resources
        if events["oom"] != 0 or events["oom_kill"] != 0:
            raise MeasureError("measurement recorded cgroup OOM activity")
    return json_totals_diagnostics(totals)


def stdout_summary(report: dict[str, object]) -> dict[str, object]:
    """Avoid streaming the physical LCOV set and full coverage summaries to CI logs."""
    results = report.get("results")
    concise_results: list[dict[str, object]] = []
    if isinstance(results, list):
        for result in results:
            if not isinstance(result, dict):
                continue
            signature = result.get("physical_line_signature")
            resources = result.get("resources")
            after = resources.get("after") if isinstance(resources, dict) else None
            concise_results.append(
                {
                    "replicate": result.get("replicate"),
                    "global_test_threads": result.get("global_test_threads"),
                    "exit_code": result.get("exit_code"),
                    "elapsed_seconds": result.get("elapsed_seconds"),
                    "coverage_totals": result.get("coverage_totals"),
                    "physical_line_count": signature.get("physical_line_count") if isinstance(signature, dict) else None,
                    "physical_line_sha256": signature.get("sha256") if isinstance(signature, dict) else None,
                    "memory_peak": after.get("memory_peak") if isinstance(after, dict) else None,
                    "memory_events": after.get("memory_events") if isinstance(after, dict) else None,
                }
            )
    return {
        "schema": report.get("schema"),
        "source_sha": report.get("source_sha"),
        "comparison": report.get("comparison"),
        "results": concise_results,
    }
