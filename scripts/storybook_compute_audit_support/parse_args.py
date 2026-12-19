from __future__ import annotations
import argparse
import hashlib
import json
import subprocess
from pathlib import Path
from typing import Any
from .context import AUDIT_JSON, DEFAULT_BINARY, KNOWN_EVIDENCE, MANIFEST, ROOT


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser()
    parser.add_argument("--binary", default=str(DEFAULT_BINARY))
    parser.add_argument("--manifest", default=str(MANIFEST))
    parser.add_argument("--audit", default=str(AUDIT_JSON))
    parser.add_argument("--output", default=str(ROOT / "target/storybook-compute-audit"))
    parser.add_argument("--themes", default="dark,light")
    parser.add_argument("--presets", default="0,1,2,3")
    parser.add_argument("--skip-snapshots", action="store_true")
    parser.add_argument("--limit", type=int, default=0)
    return parser.parse_args()


def load_json(path: Path) -> Any:
    return json.loads(path.read_text())


def resolve_under_root(path: str) -> Path:
    candidate = Path(path)
    if candidate.is_absolute():
        return candidate
    return ROOT / candidate


def manifest_pages(manifest: dict[str, Any]) -> list[dict[str, Any]]:
    pages = manifest.get("ui")
    if not isinstance(pages, list):
        raise SystemExit("manifest ui must be a list")
    return pages


def required_operations(manifest: dict[str, Any], item: dict[str, Any]) -> list[str]:
    explicit = item.get("required_operations")
    if isinstance(explicit, list) and explicit:
        return [str(it) for it in explicit]
    engine = item.get("engine")
    defaults = manifest.get("defaults_by_engine", {}).get(engine, {})
    ops = defaults.get("required_operations", [])
    return [str(it) for it in ops]


def run_snapshot(
    binary: Path,
    output: Path,
    page: str,
    theme: str,
    preset: int,
    clicked: bool = False,
) -> None:
    output.parent.mkdir(parents=True, exist_ok=True)
    command = [
        str(binary),
        "--visual-snapshot",
        str(output),
        page,
        theme,
        f"preset-{preset}",
    ]
    if clicked:
        command.append("clicked")
    subprocess.run(command, cwd=ROOT, check=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)


def read_png_header(path: Path) -> tuple[int, int]:
    data = path.read_bytes()
    if not data.startswith(b"\x89PNG\r\n\x1a\n"):
        raise ValueError(f"{path} is not a PNG")
    if data[12:16] != b"IHDR":
        raise ValueError(f"{path} missing IHDR")
    return int.from_bytes(data[16:20], "big"), int.from_bytes(data[20:24], "big")


def image_stats(path: Path) -> dict[str, Any]:
    width, height = read_png_header(path)
    data = path.read_bytes()
    return {
        "path": str(path.relative_to(ROOT)),
        "width": width,
        "height": height,
        "file_size": path.stat().st_size,
        "sha256": hashlib.sha256(data).hexdigest(),
    }


def snapshot_changed(path_a: Path, path_b: Path) -> bool:
    return image_stats(path_a)["sha256"] != image_stats(path_b)["sha256"]


def scenario_index(audit: dict[str, Any]) -> dict[str, list[dict[str, Any]]]:
    index: dict[str, list[dict[str, Any]]] = {}
    for scenario in audit.get("scenarios", []):
        page = str(scenario.get("page"))
        index.setdefault(page, []).append(scenario)
    return index


def page_has_passed_kind(scenarios: list[dict[str, Any]], kind: str) -> bool:
    return any(it.get("operation_kind") == kind and it.get("passed") for it in scenarios)


def known_evidence_status(page: str, scenarios: list[dict[str, Any]]) -> dict[str, bool]:
    required = KNOWN_EVIDENCE.get(page, [])
    status = {}
    for needle in required:
        status[needle] = any(
            needle in str(it.get("operation", "")) and it.get("passed") for it in scenarios
        )
    return status


def failed_scenario_label(scenario: dict[str, Any]) -> str:
    page = scenario.get("page", "<unknown>")
    operation = scenario.get("operation", "<unknown>")
    kind = scenario.get("operation_kind", "<unknown>")
    action = scenario.get("action", "<unknown>")
    event = scenario.get("event", "<unknown>")
    diff = scenario.get("body_pixel_diff", "<unknown>")
    return (
        f"{page}: failed audit scenario {operation} "
        f"kind={kind} action={action} event={event} body_pixel_diff={diff}"
    )


def manifest_manual_acceptance_pending(item: dict[str, Any]) -> bool:
    if bool(item.get("manual_acceptance_pending")):
        return True
    gaps = item.get("gaps") or item.get("missing") or []
    return any("manual_acceptance_pending" in str(gap) for gap in gaps)
