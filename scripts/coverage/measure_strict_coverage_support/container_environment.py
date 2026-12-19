from __future__ import annotations
import hashlib
import json
import subprocess
import sys
from pathlib import Path
from typing import Any
from .measure_error import MeasureError, command
from .require_fixed_resources import volume_identity


def container_environment(inspect_data: object) -> dict[str, object]:
    """Docker inspect の実値からネットワーク隔離と offline 設定を抽出する。"""
    if not isinstance(inspect_data, list) or not inspect_data or not isinstance(inspect_data[0], dict):
        return {"network_mode": None, "cargo_net_offline": False}
    container = inspect_data[0]
    host = container.get("HostConfig")
    config = container.get("Config")
    mode = host.get("NetworkMode") if isinstance(host, dict) else None
    env = config.get("Env") if isinstance(config, dict) else None
    return {
        "network_mode": mode,
        "cargo_net_offline": isinstance(env, list) and "CARGO_NET_OFFLINE=true" in env,
    }


def clone_seed(image: str, seed: str, identity: str, name: str) -> str:
    volume = f"kuc-v072-registry-{name}"
    command(["docker", "volume", "create", volume], capture_output=True)
    command(
        [
            "docker", "run", "--rm", "--volume", f"{seed}:/seed:ro", "--volume", f"{volume}:/registry",
            image, "bash", "-c", "cp -a /seed/. /registry/",
        ],
        capture_output=True,
    )
    if volume_identity(image, volume) != identity:
        raise MeasureError("independent registry volume differs from the recorded seed")
    return volume


def container_pid(name: str) -> int | None:
    result = subprocess.run(
        ["docker", "inspect", "--format", "{{.State.Pid}}", name], text=True, capture_output=True
    )
    value = result.stdout.strip()
    return int(value) if result.returncode == 0 and value.isdecimal() and value != "0" else None


def require_json_totals(totals: object) -> dict[str, object]:
    if not isinstance(totals, dict):
        raise MeasureError("strict JSON report has no totals")
    for metric in ("functions", "lines"):
        value = totals.get(metric)
        if (
            not isinstance(value, dict)
            or type(value.get("count")) is not int
            or type(value.get("covered")) is not int
            or value["count"] <= 0
            or value["covered"] < 0
            or value["covered"] > value["count"]
            or metric == "functions" and value["covered"] != value["count"]
        ):
            raise MeasureError(f"strict JSON {metric} totals are invalid")
    return totals


def physical_line_signature(lcov: Path) -> dict[str, object]:
    """Return the exact LCOV physical DA set, including malformed input evidence."""
    result: dict[str, object] = {
        "path": str(lcov),
        "state": "missing",
        "physical_lines": [],
        "physical_line_count": 0,
        "da_count": 0,
        "zero_da_count": 0,
        "malformed_da": [],
        "duplicate_physical_lines": [],
        "sha256": None,
    }
    try:
        report = lcov.read_text(encoding="utf-8")
    except OSError as error:
        result["read_error"] = str(error)
        return result

    result["state"] = "captured"
    source: str | None = None
    physical: set[tuple[str, int]] = set()
    malformed: list[str] = []
    duplicates: list[dict[str, object]] = []
    da_count = 0
    zero_da_count = 0
    for raw_line in report.splitlines():
        if raw_line.startswith("SF:"):
            source = raw_line[3:]
            continue
        if not raw_line.startswith("DA:"):
            continue
        da_count += 1
        fields = raw_line[3:].split(",", 2)
        try:
            if source is None or not source or len(fields) not in (2, 3):
                raise ValueError
            line_number = int(fields[0])
            hit_count = int(fields[1])
            if line_number <= 0 or hit_count < 0 or len(fields) == 3 and not fields[2]:
                raise ValueError
        except ValueError:
            malformed.append(raw_line)
            continue
        entry = (source, line_number)
        if entry in physical:
            duplicates.append({"source": source, "line": line_number})
        else:
            physical.add(entry)
        if hit_count == 0:
            zero_da_count += 1
    ordered = [{"source": item[0], "line": item[1]} for item in sorted(physical)]
    serialized = json.dumps(ordered, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
    result.update(
        {
            "physical_lines": ordered,
            "physical_line_count": len(ordered),
            "da_count": da_count,
            "zero_da_count": zero_da_count,
            "malformed_da": malformed,
            "duplicate_physical_lines": duplicates,
            "sha256": hashlib.sha256(serialized).hexdigest(),
        }
    )
    return result


def write_json(path: Path, value: object) -> None:
    path.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def run_verifier(
    verifier: Path, report: Path, verifier_args: list[str], runner: Any = subprocess.run
) -> dict[str, object]:
    try:
        verification = runner(
            [sys.executable, str(verifier), *verifier_args, str(report)], text=True, capture_output=True
        )
    except OSError as error:
        return {
            "script": str(verifier), "exit_code": None, "stdout": "", "stderr": "", "error": str(error),
        }
    return {
        "script": str(verifier),
        "exit_code": verification.returncode,
        "stdout": verification.stdout.strip(),
        "stderr": verification.stderr.strip(),
    }
