"""厳密計測とその検査が同じ順序でシェルの各責務を参照する。"""
from pathlib import Path


def strict_source(path: Path) -> str:
    source = path.read_text(encoding="utf-8")
    for name in ("target", "profile", "report", "execution"):
        relative = f"coverage/{name}.sh"
        marker = f"source scripts/{relative}\n"
        if marker in source:
            source = source.replace(marker, (path.parent / relative).read_text(encoding="utf-8"))
    return source
