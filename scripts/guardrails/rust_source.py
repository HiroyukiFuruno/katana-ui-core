"""Rust の明示された子モジュールを、同じ責務の検査対象としてたどる。"""
from pathlib import Path
import re

CHILD = re.compile(
    r'^(?P<test>#\[cfg\(test\)\]\s*)?'
    r'#\[path\s*=\s*"(?P<path>[^"]+\.rs)"\]\s*'
    r'(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*;',
    re.MULTILINE,
)


def read_module(path: Path, *, include_tests: bool = True) -> str:
    visited = set()

    def visit(file: Path) -> str:
        if file in visited:
            return ""
        visited.add(file)
        source = file.read_text(encoding="utf-8")
        if file.suffix != ".rs":
            return source
        parts = [source]
        for include in re.finditer(r'^include!\("([a-zA-Z0-9_]+\.rs)"\);', source, re.MULTILINE):
            child = file.with_name(include[1])
            if child.is_file():
                parts.append(visit(child))
        for match in CHILD.finditer(source):
            if not include_tests and match["test"]:
                continue
            relative = Path(match["path"])
            # 同じディレクトリの他の部品まで取り込むと、別部品の実装で契約が通ってしまう。
            if relative.parts[0] != file.stem or ".." in relative.parts:
                continue
            child = file.parent / relative
            if child.is_file():
                parts.append(visit(child))
        return "\n".join(parts)

    return visit(path)
