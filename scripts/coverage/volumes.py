#!/usr/bin/env python3
"""KUC coverageだけのキャッシュ容量と参照状態を管理する。"""
import argparse
import json
import subprocess
from datetime import datetime, timezone
from pathlib import Path

OWNED = ("kuc-coverage-target", "kuc-coverage-cargo-registry")
USAGE = Path(__file__).resolve().parents[2] / "tmp/maintenance/coverage-volume-usage.json"


def docker(*args):
    return subprocess.run(["docker", *args], check=True, text=True, capture_output=True).stdout


def inventory(names=OWNED):
    existing = set(docker("volume", "ls", "--format", "{{.Name}}").splitlines())
    sizes = {row["Name"]: row["Size"] for row in json.loads(docker("system", "df", "-v", "--format", "{{json .Volumes}}")) or []}
    usage = json.loads(USAGE.read_text()) if USAGE.exists() else {}
    return [{"name": name, "size": sizes.get(name, "unknown"),
             "references": docker("ps", "-a", "--filter", f"volume={name}", "--format", "{{.ID}}").splitlines(),
             "last_used": usage.get(name, "unknown")} for name in names if name in existing]


def remove_unused(names=OWNED):
    removed = []
    for row in inventory(names):
        if not row["references"]:
            # Docker自身も参照中のvolume削除を拒否する。forceは使用しない。
            docker("volume", "rm", row["name"])
            removed.append(row["name"])
    return removed


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("preview", "remove-unused", "mark-used"))
    mode = parser.parse_args().mode
    if mode == "mark-used":
        USAGE.parent.mkdir(parents=True, exist_ok=True)
        temporary = USAGE.with_suffix(".json.tmp")
        temporary.write_text(json.dumps(dict.fromkeys(OWNED, datetime.now(timezone.utc).isoformat())) + "\n")
        temporary.replace(USAGE)
    else:
        print(json.dumps(remove_unused() if mode == "remove-unused" else inventory(), ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
