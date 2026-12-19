from __future__ import annotations
import json
from pathlib import Path
from storybook_manual_acceptance_smoke import (
    EVIDENCE_PATH,
    manual_acceptance_evidence_report_failures,
)
from .manifest_change import approve_ledger_pages, approve_manifest_pages
from .parse_args import (
    enforce_next_pending_page,
    enforce_single_pending_page,
    manual_acceptance_approval_failures,
    parse_args,
)


def approve_manual_acceptance(
    manifest_path: Path,
    ledger_path: Path,
    evidence_path: Path,
    approval_log_path: Path,
    pages: set[str],
    dry_run: bool = False,
) -> list[str]:
    enforce_single_pending_page(manifest_path, pages)
    enforce_next_pending_page(manifest_path, pages)
    approval_failures = manual_acceptance_approval_failures(
        manifest_path,
        approval_log_path,
        pages,
    )
    if approval_failures:
        raise ValueError(
            "manual acceptance approval is not ready: "
            + "; ".join(approval_failures)
        )
    evidence_failures = manual_acceptance_evidence_report_failures(
        manifest_path,
        evidence_path,
        pages,
    )
    if evidence_failures:
        raise ValueError(
            "manual acceptance evidence is not ready: "
            + "; ".join(evidence_failures)
        )
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    manifest_changes = approve_manifest_pages(manifest, pages)
    ledger_source = ledger_path.read_text(encoding="utf-8")
    ledger_next, ledger_changes = approve_ledger_pages(ledger_source, pages)

    missing = sorted(pages - {change.page for change in manifest_changes})
    if missing:
        raise ValueError(f"manual acceptance page is not pending in manifest: {', '.join(missing)}")
    ledger_pages = {page for page, _count, main_count in ledger_changes if main_count > 0}
    missing_ledger = sorted(pages - ledger_pages)
    if missing_ledger:
        raise ValueError(
            "manual acceptance ledger row is missing or not pending: "
            + ", ".join(missing_ledger)
        )
    if not dry_run:
        manifest_path.write_text(
            json.dumps(manifest, ensure_ascii=False, indent=2) + "\n",
            encoding="utf-8",
        )
        ledger_path.write_text(ledger_next, encoding="utf-8")
    output = [
        f"{change.page}: manifest {change.before_status}->{change.after_status}"
        for change in manifest_changes
    ]
    output.extend(f"{page}: ledger {count} row(s)" for page, count, _main_count in ledger_changes)
    if dry_run:
        output.append("dry-run: no files changed")
    return output


def main() -> int:
    args = parse_args()
    pages = set(args.page)
    try:
        result = approve_manual_acceptance(
            args.manifest,
            args.ledger,
            args.evidence,
            args.approval_log,
            pages,
            args.dry_run,
        )
    except ValueError as error:
        print(f"storybook manual acceptance approve failed: {error}")
        return 1
    for line in result:
        print(line)
    return 0
