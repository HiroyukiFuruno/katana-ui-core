from pathlib import Path
import re
from .context import (
    CANVAS_REQUIRED_PAGES_BLOCK_PATTERN,
    CONTRACT_DOC,
    JUSTFILE,
    READY_LINK_TOKENS,
    REQUIRED_COUNT_PATTERN,
    REQUIRED_DOC_TOKENS,
    REQUIREMENTS_RS,
    REQUIREMENT_GATE,
    ROOT,
    SUMMARY_COUNT_PATTERN,
    TASKS,
    TASK_REQUIRED_TOKENS,
)


def relative(path: Path) -> str:
    try:
        return path.relative_to(ROOT).as_posix()
    except ValueError:
        return path.as_posix()


def read(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def required_pages_from_source(source: str) -> tuple[str, ...]:
    match = CANVAS_REQUIRED_PAGES_BLOCK_PATTERN.search(source)
    if match is None:
        raise ValueError("Canvas required-pages block not found")
    pages = re.findall(r'"([a-z0-9-]+)"', match.group("body"))
    if not pages:
        raise ValueError("Canvas required-pages block is empty")
    return tuple(pages)


def required_pages() -> tuple[str, ...]:
    return required_pages_from_source(read(REQUIREMENTS_RS))


def doc_failures() -> list[str]:
    if not CONTRACT_DOC.exists():
        return [f"{relative(CONTRACT_DOC)}: Storybook consumer contract doc is missing"]
    source = read(CONTRACT_DOC)
    failures = [
        f"{relative(CONTRACT_DOC)}: missing token `{token}`"
        for token in REQUIRED_DOC_TOKENS
        if token not in source
    ]
    if "ready" not in source and "Ready" not in source:
        failures.append(f"{relative(CONTRACT_DOC)}: ready condition is not defined")
    return failures


def gate_failures() -> list[str]:
    failures: list[str] = []
    if not JUSTFILE.exists():
        return [f"{relative(JUSTFILE)}: Justfile is missing"]
    justfile_source = read(JUSTFILE)
    required_lines = (
        "scripts/assert-storybook-consumer-contract.py --self-test",
        "scripts/assert-storybook-consumer-contract.py",
    )
    for line in required_lines:
        if line not in justfile_source:
            failures.append(f"{relative(JUSTFILE)}: kuc-guardrails missing `{line}`")
    if not REQUIREMENT_GATE.exists():
        failures.append(f"{relative(REQUIREMENT_GATE)}: storybook requirement gate is missing")
    return failures


def tasks_failures() -> list[str]:
    if not TASKS.exists():
        return [f"{relative(TASKS)}: tasks.md is missing"]
    source = read(TASKS)
    failures = [
        f"{relative(TASKS)}: consumer contract task missing `{token}`"
        for token in TASK_REQUIRED_TOKENS
        if token not in source
    ]
    readiness_audit_pattern = re.compile(
        r"- \[(?: |x)\].*全 Storybook page の readiness audit",
        flags=re.IGNORECASE,
    )
    if not readiness_audit_pattern.search(source):
        failures.append(f"{relative(TASKS)}: readiness audit task entry is missing")
    if "ready" in source.lower():
        missing_links = [token for token in READY_LINK_TOKENS if token.lower() not in source.lower()]
        if missing_links:
            failures.append(
                f"{relative(TASKS)}: ready criteria is not linked to consumer contract tokens: {', '.join(missing_links)}"
            )
    return failures


def parse_readiness_rows(source: str) -> list[tuple[str, str, str, str]]:
    rows: list[tuple[str, str, str, str]] = []
    for line in source.splitlines():
        if not line.startswith("|"):
            continue
        parts = [part.strip() for part in line.strip().strip("|").split("|")]
        if len(parts) != 4:
            continue
        page, status, evidence, missing = parts
        if page in {"page", "---"}:
            continue
        rows.append((page, status, evidence, missing))
    return rows


def parse_leaf_change_rows(source: str) -> list[tuple[str, str, str, str, str, str]]:
    rows: list[tuple[str, str, str, str, str, str]] = []
    for line in source.splitlines():
        if not line.startswith("|"):
            continue
        parts = [part.strip() for part in line.strip().strip("|").split("|")]
        if len(parts) != 6:
            continue
        group, page, leaf_change, input_source, page_rendering, remaining = parts
        if group in {"group", "---"}:
            continue
        rows.append(
            (
                group,
                page.strip("`"),
                leaf_change.strip("`"),
                input_source,
                page_rendering,
                remaining,
            )
        )
    return rows


def parse_summary_counts(source: str) -> dict[str, int]:
    counts: dict[str, int] = {}
    for match in SUMMARY_COUNT_PATTERN.finditer(source):
        counts[match.group("status").lower()] = int(match.group("count"))
    return counts


def documented_required_count(source: str) -> int | None:
    match = REQUIRED_COUNT_PATTERN.search(source)
    if match is None:
        return None
    raw_count = match.group("required_count") or match.group("menu_count")
    return int(raw_count)
