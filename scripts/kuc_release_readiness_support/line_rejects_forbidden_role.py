from guardrails.rust_source import read_module
from pathlib import Path
import re
from .allowed_no_image_contexts import FORBIDDEN_IMAGE_GATE_TERMS, FORBIDDEN_STORYBOOK_ROLE_TERMS
from .root import (
    GATE_FILES,
    LEGACY_CATALOG_CONTRACT,
    LEGACY_DOD,
    REPOSITORY_POLICY_FILES,
    ROOT,
    STORYBOOK_REQUIREMENT_GATE,
)
from .traceability_requirements import LEGACY_DOD_TRACE, TRACEABILITY_REQUIREMENTS
from .viewer_consumer_event_contract_failures import line_is_allowed_history_or_rejection


def line_rejects_forbidden_role(line: str) -> bool:
    if "ではなく" in line:
        before_rejection = line.split("ではなく", maxsplit=1)[0]
        if any(term in before_rejection for term in FORBIDDEN_STORYBOOK_ROLE_TERMS):
            return True
    return line_is_allowed_history_or_rejection(line)


def storybook_role_failures(paths: tuple[Path, ...] = REPOSITORY_POLICY_FILES) -> list[str]:
    failures: list[str] = []
    for path in paths:
        source = read_module(path)
        for line_number, line in enumerate(source.splitlines(), start=1):
            if any(term in line for term in FORBIDDEN_STORYBOOK_ROLE_TERMS) and not line_rejects_forbidden_role(line):
                failures.append(
                    f"{path.relative_to(ROOT)}:{line_number}: Storybook role policy rejects this wording: {line.strip()}"
                )
    return failures


def image_gate_failures(paths: tuple[Path, ...] = GATE_FILES) -> list[str]:
    failures: list[str] = []
    for path in paths:
        source = read_module(path)
        for line_number, line in enumerate(source.splitlines(), start=1):
            if path.name == "Justfile" and not line.strip().startswith("storybook-regression:"):
                continue
            for term in FORBIDDEN_IMAGE_GATE_TERMS:
                if term in line:
                    failures.append(
                        f"{path.relative_to(ROOT)}:{line_number}: no-image gate rejects `{term}` in release/storybook gate"
                    )
    return failures


def traceability_failures() -> list[str]:
    failures: list[str] = []
    for requirement_id, path, tokens in TRACEABILITY_REQUIREMENTS:
        source = read_module(path)
        missing = [token for token in tokens if token not in source]
        for token in missing:
            failures.append(
                f"{path.relative_to(ROOT)}: requirement {requirement_id} traceability missing `{token}`"
            )
    return failures


def legacy_dod_ids(source: str) -> set[str]:
    return set(re.findall(r"^\|\s*(\d{2})\s*\|", source, re.MULTILINE))


def legacy_contract_tokens(source: str) -> set[str]:
    return set(re.findall(r'\("(\d{2}-[^"]+)",\s*&\[', source))


def legacy_gate_markers(source: str) -> set[str]:
    return set(re.findall(r"\blegacy-\d{2}-[a-z0-9-]+\b", source))


def legacy_dod_trace_failures(
    dod_source: str | None = None,
    contract_source: str | None = None,
    gate_source: str | None = None,
) -> list[str]:
    dod_source = LEGACY_DOD.read_text(encoding="utf-8") if dod_source is None else dod_source
    contract_source = (
        LEGACY_CATALOG_CONTRACT.read_text(encoding="utf-8")
        if contract_source is None
        else contract_source
    )
    gate_source = (
        STORYBOOK_REQUIREMENT_GATE.read_text(encoding="utf-8")
        if gate_source is None
        else gate_source
    )

    dod_ids = legacy_dod_ids(dod_source)
    contract_tokens = legacy_contract_tokens(contract_source)
    gate_markers = legacy_gate_markers(gate_source)
    failures: list[str] = []
    for legacy_id, (contract_token, gate_marker) in LEGACY_DOD_TRACE.items():
        if legacy_id not in dod_ids:
            failures.append(f"{LEGACY_DOD.relative_to(ROOT)}: legacy DoD row {legacy_id} is missing")
        if contract_token not in contract_tokens:
            failures.append(
                f"{LEGACY_CATALOG_CONTRACT.relative_to(ROOT)}: legacy DoD {legacy_id} missing `{contract_token}`"
            )
        if gate_marker not in gate_markers:
            failures.append(
                f"{STORYBOOK_REQUIREMENT_GATE.relative_to(ROOT)}: legacy DoD {legacy_id} missing `{gate_marker}`"
            )
    return failures
