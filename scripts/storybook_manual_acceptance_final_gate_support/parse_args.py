from __future__ import annotations
import argparse
import json
from pathlib import Path
from typing import Any
from storybook_manual_acceptance_queue import MANIFEST_PATH, MANUAL_GATE, manual_acceptance_queue
from storybook_manual_acceptance_approve import APPROVAL_LOG_PATH
from storybook_manual_acceptance_smoke import EVIDENCE_PATH
from .ledger_path import LEDGER_PATH, PRIORITY_ORDER_PATH, REQUIRED_MANUAL_ACCEPTANCE_PAGES


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser()
    parser.add_argument("--manifest", type=Path, default=MANIFEST_PATH)
    parser.add_argument("--ledger", type=Path, default=LEDGER_PATH)
    parser.add_argument("--approval-log", type=Path, default=APPROVAL_LOG_PATH)
    parser.add_argument("--evidence", type=Path, default=EVIDENCE_PATH)
    parser.add_argument("--priority-order", type=Path, default=PRIORITY_ORDER_PATH)
    return parser.parse_args()


def required_page_order_failures(entries: list[Any], label: str) -> list[str]:
    pages = [
        entry.get("page")
        for entry in entries
        if isinstance(entry, dict) and isinstance(entry.get("page"), str)
    ]
    required = list(REQUIRED_MANUAL_ACCEPTANCE_PAGES)
    if pages == required:
        return []
    return [
        f"{label} order must match manual acceptance dependency order: {', '.join(required)}"
    ]


def evidence_contract_by_page(manifest: dict[str, Any]) -> dict[str, list[dict[str, str]]]:
    entries = manifest.get("ui", [])
    if not isinstance(entries, list):
        return {}
    values_by_page: dict[str, list[dict[str, str]]] = {}
    for entry in entries:
        if not isinstance(entry, dict):
            continue
        page = entry.get("page")
        value = entry.get("acceptance_evidence_contract", [])
        if isinstance(page, str) and isinstance(value, list):
            values_by_page[page] = [
                item
                for item in value
                if isinstance(item, dict)
                and all(isinstance(key, str) and isinstance(item_value, str) for key, item_value in item.items())
            ]
    return values_by_page


def minimum_observation_frames_by_page(manifest: dict[str, Any]) -> dict[str, int]:
    entries = manifest.get("ui", [])
    if not isinstance(entries, list):
        return {}
    values_by_page: dict[str, int] = {}
    for entry in entries:
        if not isinstance(entry, dict):
            continue
        page = entry.get("page")
        frames = entry.get("minimum_observation_frames")
        if isinstance(page, str) and isinstance(frames, int):
            values_by_page[page] = frames
    return values_by_page


def string_field_by_page(manifest: dict[str, Any], key: str) -> dict[str, str]:
    entries = manifest.get("ui", [])
    if not isinstance(entries, list):
        return {}
    values_by_page: dict[str, str] = {}
    for entry in entries:
        if not isinstance(entry, dict):
            continue
        page = entry.get("page")
        value = entry.get(key)
        if isinstance(page, str) and isinstance(value, str):
            values_by_page[page] = value
    return values_by_page


def unique_entries_by_required_page(
    entries: list[Any],
    label: str,
) -> tuple[dict[str, dict[str, Any]], list[str]]:
    expected = set(REQUIRED_MANUAL_ACCEPTANCE_PAGES)
    by_page: dict[str, dict[str, Any]] = {}
    failures: list[str] = []
    for index, entry in enumerate(entries):
        if not isinstance(entry, dict):
            failures.append(f"{label}[{index}]: entry must be an object")
            continue
        page = entry.get("page")
        if not isinstance(page, str) or not page:
            failures.append(f"{label}[{index}]: page must be a non-empty string")
            continue
        if page not in expected:
            failures.append(f"{page}: {label} has unexpected page")
            continue
        if page in by_page:
            failures.append(f"{page}: {label} entry is duplicated")
            continue
        by_page[page] = entry
    return by_page, failures


def load_json_array(path: Path, label: str) -> list[Any] | str:
    if not path.exists():
        return f"{path}: {label} is missing"
    payload = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(payload, list):
        return f"{path}: {label} must be an array"
    return payload


def string_values(values: Any) -> list[str]:
    if not isinstance(values, list):
        return []
    return [value for value in values if isinstance(value, str)]


def is_manual_acceptance_target(entry: dict[str, Any]) -> bool:
    return bool(
        string_values(entry.get("acceptance_checks", []))
        or string_values(entry.get("acceptance_observations", []))
    )
