"""入口から実際に import された検査モジュールだけを追跡する。"""
import ast
from pathlib import Path


def read_support(entry: Path, package: str) -> str:
    directory = entry.parent / package
    visited = set()

    def visit(path: Path) -> str:
        if path in visited:
            return ""
        visited.add(path)
        source = path.read_text(encoding="utf-8")
        if not directory.is_dir():
            return source
        parts = [source]
        for node in ast.parse(source).body:
            if not isinstance(node, ast.ImportFrom) or not node.module:
                continue
            if node.level == 1 and path.parent == directory:
                name = node.module
            elif node.level == 0 and node.module.startswith(package + "."):
                name = node.module[len(package) + 1:]
            else:
                continue
            if name.isidentifier():
                parts.append(visit(directory / f"{name}.py"))
        return "\n".join(parts)

    return visit(entry)
