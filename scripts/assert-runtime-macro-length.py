#!/usr/bin/env python3
"""巨大な実行時分岐を式macroへ移して関数長検査から隠す変更を拒否する。"""
import json
from pathlib import Path
import re
import sys


def mask_non_code(source):
    result = list(source)
    pattern = re.compile(r"""//[^\n]*|/\*|(?:br|r)(?P<hash>\#*)"|b?"|'(?:\\.|[^'\n])'""")
    offset = 0
    while match := pattern.search(source, offset):
        start, end = match.span()
        token = match.group()
        if token == "/*":
            depth = 1
            while depth and end < len(source):
                if source.startswith("/*", end): depth += 1; end += 2
                elif source.startswith("*/", end): depth -= 1; end += 2
                else: end += 1
        elif match.group("hash") is not None:
            closing = '"' + match.group("hash")
            finish = source.find(closing, end)
            end = len(source) if finish < 0 else finish + len(closing)
        elif token in ('"', 'b"'):
            while end < len(source):
                if source[end] == "\\": end += 2
                elif source[end] == '"': end += 1; break
                else: end += 1
        for index in range(start, min(end, len(source))):
            if source[index] != "\n": result[index] = " "
        offset = end
    return "".join(result)


def closing_brace(source, opening):
    depth = 0
    for index in range(opening, len(source)):
        if source[index] == "{": depth += 1
        elif source[index] == "}":
            depth -= 1
            if depth == 0: return index
    return len(source)


def violations(source, limit):
    masked = mask_non_code(source)
    failures = []
    for macro in re.finditer(r"\bmacro_rules!\s+(\w+)\s*\{", masked):
        start = masked.index("{", macro.start())
        body = masked[start:closing_brace(masked, start) + 1]
        for arm in re.finditer(r"=>\s*\{", body):
            opening = body.index("{", arm.start())
            expression = body[opening:closing_brace(body, opening) + 1]
            # 型・メソッドを生成する既存の宣言macroと実行時分岐を区別する。
            if re.search(r"\b(?:fn|struct|enum|impl|trait)\b", expression): continue
            if not re.search(r"\b(?:match|if|while|loop)\b", expression): continue
            lines = sum(bool(line.strip()) for line in expression.splitlines())
            if lines > limit:
                line = masked[:start + opening].count("\n") + 1
                failures.append(f"{line}: macro {macro.group(1)} hides {lines} lines of runtime dispatch (limit {limit}); extract ordinary helper functions")
    return failures


def main():
    root = Path(__file__).resolve().parents[1]
    config = json.loads((root / "kal.json").read_text())
    limit = config["rules"]["function-length"]["threshold"]
    failures = []
    for source_root in config["source_roots"]:
        for path in (root / source_root).rglob("*.rs"):
            failures.extend(f"{path.relative_to(root)}:{failure}" for failure in violations(path.read_text(), limit))
    if failures:
        print("\n".join(failures), file=sys.stderr)
        return 1
    print("runtime macro length guard passed")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
