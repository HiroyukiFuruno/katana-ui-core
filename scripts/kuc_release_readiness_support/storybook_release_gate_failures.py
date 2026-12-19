from guardrails.rust_source import read_module
from pathlib import Path
import json
import re
from .missing_tokens import (
    missing_tokens,
    path_label,
    storybook_effective_list_failures,
    storybook_effective_test_failures,
)
from .root import (
    CHANGE,
    DESIGN,
    INCOMPLETE_TASK,
    QUALITY_CONTRACT,
    QUALITY_SPEC,
    RELEASE_TRACK_CHANGE,
    ROOT,
    STORYBOOK_SPEC,
    TASKS,
)


def storybook_release_gate_failures(
    root: Path = ROOT,
    manifest_source: str | None = None,
    ledger_source: str | None = None,
) -> list[str]:
    manifest_path = root / "docs/storybook-77ui-interaction-manifest.json"
    ledger_path = root / "docs/storybook-77ui-deep-audit-ledger.md"
    failures: list[str] = []

    if manifest_source is None:
        if not manifest_path.exists():
            failures.append(f"{path_label(manifest_path, root)}: Storybook interaction manifest is missing")
            return failures
        manifest_source = manifest_path.read_text(encoding="utf-8")

    try:
        manifest = json.loads(manifest_source)
    except json.JSONDecodeError as error:
        failures.append(
            f"{path_label(manifest_path, root)}:{error.lineno}: Storybook interaction manifest is invalid JSON"
        )
        return failures

    pages = manifest.get("ui") if isinstance(manifest, dict) else None
    if not isinstance(pages, list):
        failures.append(f"{path_label(manifest_path, root)}: Storybook interaction manifest missing `ui` list")
        pages = []
    if len(pages) != 77:
        failures.append(
            f"{path_label(manifest_path, root)}: Storybook interaction manifest must cover 77 UI pages, found {len(pages)}"
        )

    seen_pages: set[str] = set()
    for index, entry in enumerate(pages, start=1):
        if not isinstance(entry, dict):
            failures.append(
                f"{path_label(manifest_path, root)}: Storybook manifest row {index} is not an object"
            )
            continue
        page = str(entry.get("page") or f"<missing:{index}>")
        if page in seen_pages:
            failures.append(f"{path_label(manifest_path, root)}: duplicate Storybook page `{page}`")
        seen_pages.add(page)
        audit_status = entry.get("audit_status")
        if audit_status != "verified":
            failures.append(
                f"{path_label(manifest_path, root)}: Storybook page `{page}` has audit_status `{audit_status}`, not `verified`"
            )
        failures.extend(
            storybook_effective_list_failures(manifest_path, root, manifest, entry, page)
        )
        failures.extend(
            storybook_effective_test_failures(manifest_path, root, manifest, entry, page)
        )
        gaps = entry.get("gaps") or []
        if not isinstance(gaps, list):
            failures.append(f"{path_label(manifest_path, root)}: Storybook page `{page}` gaps must be a list")
            continue
        for gap in gaps:
            if "manual_acceptance_pending" in str(gap):
                failures.append(
                    f"{path_label(manifest_path, root)}: Storybook page `{page}` still has `manual_acceptance_pending` gap"
                )

    if ledger_source is None:
        if not ledger_path.exists():
            failures.append(f"{path_label(ledger_path, root)}: Storybook deep audit ledger is missing")
            return failures
        ledger_source = ledger_path.read_text(encoding="utf-8")

    ledger_rows = 0
    for line_number, line in enumerate(ledger_source.splitlines(), start=1):
        if not line.startswith("|"):
            continue
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if len(cells) < 6 or cells[0] in {"No", "---:"}:
            continue
        if not re.match(r"^\d{2}[a-z]?$", cells[0]):
            continue
        ledger_rows += 1
        status = cells[-1]
        ui_name = cells[1]
        if status != "実証済み":
            failures.append(
                f"{path_label(ledger_path, root)}:{line_number}: Storybook ledger row `{ui_name}` is `{status}`, not `実証済み`"
            )
    if ledger_rows < 77:
        failures.append(
            f"{path_label(ledger_path, root)}: Storybook ledger must contain at least 77 audited UI rows, found {ledger_rows}"
        )

    return failures


def incomplete_task_line_failures(path: Path, source: str, root: Path = ROOT) -> list[str]:
    return [
        f"{path_label(path, root)}:{source[:match.start()].count(chr(10)) + 1}: {match.group(0)}"
        for match in INCOMPLETE_TASK.finditer(source)
    ]


def incomplete_task_failures(path: Path = TASKS, root: Path = ROOT) -> list[str]:
    source = read_module(path)
    return incomplete_task_line_failures(path, source, root)


def is_release_track_change(name: str) -> bool:
    return (
        name == CHANGE.name
        or name.startswith("storybook-page-")
        or bool(RELEASE_TRACK_CHANGE.match(name))
    )


def release_track_task_files(root: Path = ROOT) -> list[Path]:
    changes = root / "openspec/changes"
    if not changes.exists():
        return []
    return [
        change / "tasks.md"
        for change in sorted(changes.iterdir())
        if change.is_dir() and is_release_track_change(change.name)
    ]


def release_track_task_failures(root: Path = ROOT) -> list[str]:
    failures: list[str] = []
    for path in release_track_task_files(root):
        if not path.exists():
            failures.append(f"{path_label(path, root)}: release-track tasks.md is missing")
            continue
        failures.extend(incomplete_task_failures(path, root))
    return failures


def dod_failures() -> list[str]:
    required = ("katana", "katana-chat-ui", "v0.1.0", "Storybook")
    failures: list[str] = []
    for path in (DESIGN, STORYBOOK_SPEC, QUALITY_SPEC, QUALITY_CONTRACT):
        failures.extend(missing_tokens(path, required))
    return failures
