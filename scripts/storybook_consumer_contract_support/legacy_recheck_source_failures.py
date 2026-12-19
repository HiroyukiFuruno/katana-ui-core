from pathlib import Path
import re
from .context import (
    ALLOWED_NEGATION_TOKENS,
    FORBIDDEN_READY_EVIDENCE_PATTERNS,
    LEGACY_RECHECK_DATE_TOKEN,
    LEGACY_RECHECK_DOC,
    LEGACY_RECHECK_HEADERS,
    LEGACY_RECHECK_REQUIRED_PATHS,
)
from .relative import read, relative


def legacy_recheck_source_failures(source: str) -> list[str]:
    lowered = source.lower()
    failures: list[str] = []
    if LEGACY_RECHECK_DATE_TOKEN not in source:
        failures.append(
            f"{relative(LEGACY_RECHECK_DOC)}: missing recheck date"
        )
    for header in LEGACY_RECHECK_HEADERS:
        if header not in lowered:
            failures.append(
                f"{relative(LEGACY_RECHECK_DOC)}: missing table header `{header}`"
            )
    for path in LEGACY_RECHECK_REQUIRED_PATHS:
        if path not in source:
            failures.append(
                f"{relative(LEGACY_RECHECK_DOC)}: missing evidence path `{path}`"
            )

    ids: set[int] = set()
    for line in source.splitlines():
        if not line.startswith("|"):
            continue
        parts = [part.strip() for part in line.strip().strip("|").split("|")]
        if len(parts) != len(LEGACY_RECHECK_HEADERS):
            continue
        if parts[0] in {"legacy id", "---"}:
            continue
        if not re.fullmatch(r"\d{2}", parts[0]):
            failures.append(
                f"{relative(LEGACY_RECHECK_DOC)}: invalid legacy id format `{parts[0]}`"
            )
            continue
        legacy_id = int(parts[0])
        if legacy_id < 1 or legacy_id > 24:
            failures.append(
                f"{relative(LEGACY_RECHECK_DOC)}: legacy id out of range `{parts[0]}`"
            )
            continue
        if legacy_id in ids:
            failures.append(
                f"{relative(LEGACY_RECHECK_DOC)}: duplicate legacy id `{parts[0]}`"
            )
            continue
        ids.add(legacy_id)
        if any(not item for item in parts[1:]):
            failures.append(
                f"{relative(LEGACY_RECHECK_DOC)}: legacy id `{parts[0]}` has an empty column"
            )
            continue
        if any(".rs" not in item for item in parts[2:]):
            failures.append(
                f"{relative(LEGACY_RECHECK_DOC)}: legacy id `{parts[0]}` columns must reference `.rs` evidence"
            )

    missing_ids = [str(it).zfill(2) for it in range(1, 25) if it not in ids]
    if missing_ids:
        failures.append(
            f"{relative(LEGACY_RECHECK_DOC)}: missing legacy ids: {', '.join(missing_ids)}"
        )
    return failures


def legacy_recheck_failures() -> list[str]:
    if not LEGACY_RECHECK_DOC.exists():
        return [f"{relative(LEGACY_RECHECK_DOC)}: legacy recheck doc is missing"]
    return legacy_recheck_source_failures(read(LEGACY_RECHECK_DOC))


def ready_evidence_failures(paths: tuple[Path, ...]) -> list[str]:
    failures: list[str] = []
    for path in paths:
        if not path.exists():
            continue
        source = read(path)
        for line_number, line in enumerate(source.splitlines(), start=1):
            lowered = line.lower()
            if any(token in line for token in ALLOWED_NEGATION_TOKENS) or "reject" in lowered:
                continue
            for pattern in FORBIDDEN_READY_EVIDENCE_PATTERNS:
                if re.search(pattern, line, flags=re.IGNORECASE):
                    failures.append(
                        f"{relative(path)}:{line_number}: forbidden Storybook ready evidence: {line.strip()}"
                    )
                    break
    return failures
