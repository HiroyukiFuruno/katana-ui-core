from __future__ import annotations
from pathlib import Path


def write_ledger_with_text_already_verified(root: Path) -> Path:
    ledger = root / "ledger.md"
    ledger.write_text(
        "\n".join(
            [
                "| No | UI | 不足 | あるべき姿 | 設計/階層監査観点 | 現判定 |",
                "| ---: | --- | --- | --- | --- | --- |",
                "| 01 | text | Storybook ユーザー確認済み。 | ok | ok | 実証済み |",
                "| 10 | checkbox | Storybook ユーザー確認は未完了。 | ok | ok | manual_acceptance_pending |",
                "| 10a | checkbox follow-up | detail | ok | ok | manual_acceptance_pending |",
                "",
            ]
        ),
        encoding="utf-8",
    )
    return ledger
