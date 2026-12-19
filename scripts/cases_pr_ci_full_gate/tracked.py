from __future__ import annotations
import subprocess
from pathlib import Path


def tracked(path: str) -> str:
    return subprocess.run(
        ["git", "show", f":{path}"],
        check=True,
        text=True,
        capture_output=True,
    ).stdout


def working_tree(path: str) -> str:
    return (Path(__file__).resolve().parents[2] / path).read_text(encoding="utf-8")


def pull_request_block(workflow: str) -> str:
    lines = workflow.splitlines(keepends=True)
    start = lines.index("  pull_request:\n")
    end = next(
        (
            index
            for index in range(start + 1, len(lines))
            if lines[index].strip() and not lines[index][0].isspace()
        ),
        len(lines),
    )
    return "".join(lines[start:end])
