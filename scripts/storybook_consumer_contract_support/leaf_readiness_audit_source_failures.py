from .context import READINESS_AUDIT_DOC
from .relative import documented_required_count, parse_leaf_change_rows, relative


def leaf_readiness_audit_source_failures(
    source: str, required: tuple[str, ...]
) -> list[str]:
    failures: list[str] = []
    documented_count = documented_required_count(source)
    if documented_count is None:
        failures.append(
            f"{relative(READINESS_AUDIT_DOC)}: required page count line is missing"
        )
    elif documented_count != len(required):
        failures.append(
            f"{relative(READINESS_AUDIT_DOC)}: required count mismatch doc={documented_count} actual={len(required)}"
        )

    if (
        "leaf change harness coverage gate 通過" not in source
        or "完了根拠ではない" not in source
    ):
        failures.append(
            f"{relative(READINESS_AUDIT_DOC)}: leaf change harness coverage summary is missing"
        )

    rows = parse_leaf_change_rows(source)
    if not rows:
        return [f"{relative(READINESS_AUDIT_DOC)}: readiness table is missing"]

    row_map: dict[str, tuple[str, str, str, str, str]] = {}
    for group, page, leaf_change, input_source, page_rendering, remaining in rows:
        if page in row_map:
            failures.append(
                f"{relative(READINESS_AUDIT_DOC)}: duplicate page entry `{page}`"
            )
            continue
        row_map[page] = (group, leaf_change, input_source, page_rendering, remaining)
        if not all((group, leaf_change, input_source, page_rendering, remaining)):
            failures.append(
                f"{relative(READINESS_AUDIT_DOC)}: `{page}` has an empty column"
            )
        expected_leaf = f"storybook-page-{page}"
        if leaf_change != expected_leaf:
            failures.append(
                f"{relative(READINESS_AUDIT_DOC)}: `{page}` leaf change mismatch `{leaf_change}`"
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
    return failures
