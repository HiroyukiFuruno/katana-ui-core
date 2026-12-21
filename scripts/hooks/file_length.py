"""変更した実装の物理行数を、コミット対象またはPRのツリーで確認する。"""
import argparse
import os
from pathlib import Path
import subprocess
import sys

LIMIT = 200
EXTENSIONS = {".just", ".rs", ".inc", ".py", ".sh", ".bash", ".ps1", ".js", ".ts", ".tsx", ".jsx"}


def git(*args: str) -> bytes:
    return subprocess.check_output(["git", *args])


def implementation(path: str) -> bool:
    return (Path(path).suffix.lower() in EXTENSIONS
            or Path(path).name.lower() in {"justfile", "dockerfile"}
            or path.startswith(".githooks/")
            or path == "scripts/openspec")


def snapshot(index: bool, selected: set[str] | None = None):
    # 部分ステージ時にも作業ツリーの短い版で超過が隠れないよう、確定対象のblobを検査する。
    records = git("ls-files", "--stage", "-z") if index else git("ls-tree", "-rz", "HEAD")
    paths = []
    objects = []
    for record in records.split(b"\0"):
        if not record:
            continue
        metadata, raw_path = record.split(b"\t", 1)
        mode, middle, last = metadata.split()
        path = os.fsdecode(raw_path)
        if index and last != b"0":
            raise ValueError(f"unmerged file: {path}")
        if mode.startswith(b"100") and implementation(path) and (selected is None or path in selected):
            paths.append(path)
            objects.append(middle if index else last)
    if not objects:
        return
    data = subprocess.check_output(["git", "cat-file", "--batch"], input=b"\n".join(objects) + b"\n")
    offset = 0
    for path, expected in zip(paths, objects, strict=True):
        end = data.index(b"\n", offset)
        oid, kind, size = data[offset:end].split()
        if oid != expected or kind != b"blob":
            raise ValueError(f"unexpected git object: {path}")
        offset = end + 1
        stop = offset + int(size)
        if data[stop:stop + 1] != b"\n":
            raise ValueError(f"incomplete git object: {path}")
        yield path, data[offset:stop]
        offset = stop + 1


def check(files) -> int:
    failures = 0
    for path, source in files:
        count = len(source.splitlines())
        if count > LIMIT:
            print(f"{path}: {count} lines (limit {LIMIT})", file=sys.stderr)
            failures += 1
    return int(failures > 0)


def main() -> int:
    parser = argparse.ArgumentParser()
    scope = parser.add_mutually_exclusive_group(required=True)
    scope.add_argument("--staged", action="store_true")
    scope.add_argument("--base")
    scope.add_argument("--all", action="store_true")
    scope.add_argument("--worktree", action="store_true")
    scope.add_argument("--index", action="store_true")
    scope.add_argument("--head", action="store_true")
    args = parser.parse_args()
    if args.index or args.head:
        return check(snapshot(args.index))
    return check(changes(args))


def changes(args):
    if args.all:
        names = git("ls-files", "-z", "--cached", "--others", "--exclude-standard")
    elif args.worktree:
        names = git("diff", "--no-renames", "--name-only", "-z", "--diff-filter=AMT", "HEAD", "--")
        names += git("ls-files", "-z", "--others", "--exclude-standard")
    else:
        revisions = ["--cached"] if args.staged else [f"{args.base}...HEAD"]
        names = git("diff", "--no-renames", "--name-only", "-z", "--diff-filter=AMT", *revisions, "--")
        yield from snapshot(args.staged, set(os.fsdecode(names).split("\0")))
        return
    for path in os.fsdecode(names).split("\0"):
        if implementation(path):
            file = Path(path)
            if not file.is_symlink() and file.exists():
                yield path, file.read_bytes()


if __name__ == "__main__":
    sys.exit(main())
