from __future__ import annotations
import json
from pathlib import Path
from typing import Any
from .operation_kinds import entry_failures
from .parse_args import parse_args


def scenario_pages(audit: dict[str, Any]) -> dict[str, list[dict[str, Any]]]:
    scenarios = audit.get("scenarios", [])
    if not isinstance(scenarios, list):
        return {}
    by_page: dict[str, list[dict[str, Any]]] = {}
    for scenario in scenarios:
        if not isinstance(scenario, dict) or not isinstance(scenario.get("page"), str):
            continue
        by_page.setdefault(scenario["page"], []).append(scenario)
    return by_page


def load_json(path: Path) -> dict[str, Any]:
    return json.loads(path.read_text(encoding="utf-8"))


def manifest_smoke_failures(manifest_path: Path, audit_path: Path) -> list[str]:
    manifest = load_json(manifest_path)
    audit = load_json(audit_path)
    failures: list[str] = []
    entries = manifest.get("ui", [])
    if not isinstance(entries, list):
        return ["manifest `ui` must be an array"]
    scenarios = scenario_pages(audit)
    for entry in entries:
        if not isinstance(entry, dict):
            failures.append("manifest ui entry must be an object")
            continue
        failures.extend(entry_failures(entry, manifest, scenarios))
    return failures


def main() -> int:
    args = parse_args()
    failures = manifest_smoke_failures(
        args.root / args.manifest,
        args.root / args.audit,
    )
    if failures:
        print("storybook manifest interaction smoke failed")
        for failure in failures:
            print(f"- {failure}")
        return 1
    print("storybook manifest interaction smoke passed")
    return 0
