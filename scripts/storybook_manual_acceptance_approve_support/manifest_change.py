from __future__ import annotations
from typing import Any
from .context import PENDING_MARKER, VERIFIED_STATUS


class ManifestChange:
    def __init__(self, page: str, before_status: str, after_status: str) -> None:
        self.page = page
        self.before_status = before_status
        self.after_status = after_status


def approve_manifest_pages(manifest: dict[str, Any], pages: set[str]) -> list[ManifestChange]:
    entries = manifest.get("ui")
    if not isinstance(entries, list):
        raise ValueError("manifest.ui must be an array")
    changes: list[ManifestChange] = []
    for entry in entries:
        if not isinstance(entry, dict):
            continue
        page = entry.get("page")
        if page not in pages:
            continue
        gaps = entry.get("gaps", [])
        if not isinstance(gaps, list) or not any(
            isinstance(gap, str) and PENDING_MARKER in gap for gap in gaps
        ):
            continue
        before = str(entry.get("audit_status", ""))
        entry["audit_status"] = "verified"
        entry["gaps"] = [
            gap
            for gap in gaps
            if not (isinstance(gap, str) and PENDING_MARKER in gap)
        ]
        changes.append(ManifestChange(page, before, "verified"))
    return changes


def ledger_page_for_ui(ui: str, pages: set[str]) -> str | None:
    for page in pages:
        if ui == page or ui.startswith(f"{page} follow-up"):
            return page
    return None


def mark_user_confirmation_done(text: str) -> str:
    replacements = {
        "Storybook ユーザー確認は未完了": "Storybook ユーザー確認済み",
        "実画面確認は未完了": "実画面確認済み",
        "手動再確認は未完了": "手動再確認済み",
    }
    for before, after in replacements.items():
        text = text.replace(before, after)
    return text


def split_markdown_row(line: str) -> list[str]:
    body = line.strip()
    if body.startswith("|"):
        body = body[1:]
    if body.endswith("|"):
        body = body[:-1]
    return body.split("|")


def join_markdown_row(cells: list[str], newline: bool) -> str:
    line = "|" + "|".join(cells) + "|"
    if newline:
        line += "\n"
    return line


def approve_ledger_pages(source: str, pages: set[str]) -> tuple[str, list[tuple[str, int, int]]]:
    counts = {page: 0 for page in pages}
    main_counts = {page: 0 for page in pages}
    output: list[str] = []
    for line in source.splitlines(keepends=True):
        approved_line = line
        if line.startswith("|"):
            cells = split_markdown_row(line)
            if len(cells) >= 6:
                ui = cells[1].strip()
                page = ledger_page_for_ui(ui, pages)
                if page and cells[-1].strip() == PENDING_MARKER:
                    cells[2] = mark_user_confirmation_done(cells[2])
                    cells[-1] = f" {VERIFIED_STATUS} "
                    approved_line = join_markdown_row(cells, line.endswith("\n"))
                    counts[page] += 1
                    if ui == page:
                        main_counts[page] += 1
        output.append(approved_line)
    return "".join(output), [
        (page, count, main_counts[page]) for page, count in sorted(counts.items()) if count
    ]
