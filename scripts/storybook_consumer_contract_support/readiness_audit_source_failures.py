from .context import P0_READY_PAGES, READINESS_AUDIT_DOC, READY_STATUS_TOKENS, REQUIREMENTS_RS
from .leaf_readiness_audit_source_failures import leaf_readiness_audit_source_failures
from .relative import (
    documented_required_count,
    parse_readiness_rows,
    parse_summary_counts,
    read,
    relative,
    required_pages,
)


def readiness_audit_source_failures(source: str, required: tuple[str, ...]) -> list[str]:
    failures: list[str] = []
    if "consumer contract readiness audit" not in source.lower():
        return [f"{relative(READINESS_AUDIT_DOC)}: missing audit title"]
    rows = parse_readiness_rows(source)
    if not rows:
        return leaf_readiness_audit_source_failures(source, required)

    documented_count = documented_required_count(source)
    if documented_count is None:
        failures.append(
            f"{relative(READINESS_AUDIT_DOC)}: required page count line is missing"
        )
    else:
        if documented_count != len(required):
            failures.append(
                f"{relative(READINESS_AUDIT_DOC)}: required count mismatch doc={documented_count} actual={len(required)}"
            )

    summary_counts = parse_summary_counts(source)
    for status in READY_STATUS_TOKENS:
        if status not in summary_counts:
            failures.append(
                f"{relative(READINESS_AUDIT_DOC)}: summary count for `{status}` is missing"
            )

    row_map: dict[str, tuple[str, str, str]] = {}
    actual_counts = {status: 0 for status in READY_STATUS_TOKENS}
    for page, status, evidence, missing in rows:
        if status not in READY_STATUS_TOKENS:
            failures.append(
                f"{relative(READINESS_AUDIT_DOC)}: `{page}` has invalid status `{status}`"
            )
            continue
        if page in row_map:
            failures.append(
                f"{relative(READINESS_AUDIT_DOC)}: duplicate page entry `{page}`"
            )
            continue
        row_map[page] = (status, evidence, missing)
        actual_counts[status] += 1

        if status == "ready":
            required_tokens = ("callback log", "state", "action", "event")
            missing_tokens = [token for token in required_tokens if token not in evidence.lower()]
            has_hit_or_rendering = (
                "hit target" in evidence.lower() or "rendering contract" in evidence.lower()
            )
            if missing_tokens:
                failures.append(
                    f"{relative(READINESS_AUDIT_DOC)}: `{page}` ready evidence missing tokens: {', '.join(missing_tokens)}"
                )
            if not has_hit_or_rendering:
                failures.append(
                    f"{relative(READINESS_AUDIT_DOC)}: `{page}` ready evidence must include hit target or rendering contract"
                )
            if ".rs" not in evidence and "scripts/" not in evidence:
                failures.append(
                    f"{relative(READINESS_AUDIT_DOC)}: `{page}` ready evidence must reference test/guard path"
                )
            if missing != "-":
                failures.append(
                    f"{relative(READINESS_AUDIT_DOC)}: `{page}` ready row must set missing to `-`"
                )

    missing_pages = [page for page in required if page not in row_map]
    if missing_pages:
        failures.append(
            f"{relative(READINESS_AUDIT_DOC)}: missing page rows: {', '.join(missing_pages)}"
        )
    extra_pages = [page for page in row_map if page not in required]
    if extra_pages:
        failures.append(
            f"{relative(READINESS_AUDIT_DOC)}: unknown page rows: {', '.join(extra_pages)}"
        )

    if len(rows) != len(required):
        failures.append(
            f"{relative(READINESS_AUDIT_DOC)}: table row count mismatch rows={len(rows)} required={len(required)}"
        )
    for status in READY_STATUS_TOKENS:
        expected = summary_counts.get(status)
        actual = actual_counts[status]
        if expected is not None and expected != actual:
            failures.append(
                f"{relative(READINESS_AUDIT_DOC)}: summary mismatch `{status}` doc={expected} table={actual}"
            )

    for page in P0_READY_PAGES:
        status = row_map.get(page, ("", "", ""))[0]
        if status != "ready":
            failures.append(
                f"{relative(READINESS_AUDIT_DOC)}: `{page}` must stay `ready` in P0 readiness checkpoint"
            )
    return failures


def readiness_audit_failures() -> list[str]:
    if not READINESS_AUDIT_DOC.exists():
        return [f"{relative(READINESS_AUDIT_DOC)}: readiness audit doc is missing"]
    source = read(READINESS_AUDIT_DOC)
    try:
        required = required_pages()
    except ValueError as error:
        return [f"{relative(REQUIREMENTS_RS)}: {error}"]
    return readiness_audit_source_failures(source, required)
