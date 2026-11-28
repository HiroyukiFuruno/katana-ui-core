#!/usr/bin/env python3
"""実Dockerで参照保護と再生成を検証する。対象は毎回固有名のテスト資源だけ。"""
import json
import uuid
import subprocess
import sys
from pathlib import Path
import volumes


def main():
    prefix = "kuc-volume-regression-" + uuid.uuid4().hex
    names = tuple(prefix + "-" + suffix for suffix in ("unused", "running", "stopped", "unrelated"))
    containers = (prefix + "-running", prefix + "-stopped")
    image = "busybox:1.37.0"
    guard = Path(__file__).resolve().parents[1] / "maintenance/cargo_guard.py"
    refused = subprocess.run([sys.executable, str(guard), "clean", "--", sys.executable, "-c", "raise SystemExit(99)"], capture_output=True, text=True)
    assert refused.returncode == 75, "just coverage-volume-test must hold the coverage guard"
    volumes.docker("pull", image)
    try:
        for name in names:
            volumes.docker("volume", "create", name)
        volumes.docker("run", "--rm", "-v", names[0] + ":/cache", image, "sh", "-c", "echo old > /cache/old")
        volumes.docker("run", "-d", "--name", containers[0], "-v", names[1] + ":/cache", image, "sleep", "300")
        volumes.docker("create", "--name", containers[1], "-v", names[2] + ":/cache", image, "true")
        before = volumes.inventory(names)
        assert len(before) == 4
        assert volumes.remove_unused(names[:3]) == [names[0]]
        remaining = set(volumes.docker("volume", "ls", "--format", "{{.Name}}").splitlines())
        assert names[0] not in remaining
        assert all(name in remaining for name in names[1:])
        regenerated = volumes.docker("run", "--rm", "-v", names[0] + ":/cache", image, "sh", "-c", "test ! -e /cache/old && echo regenerated > /cache/new && cat /cache/new")
        assert regenerated.strip() == "regenerated"
        print(json.dumps({"passed": True, "before": before, "removed": [names[0]], "regenerated": True}))
    finally:
        existing = set(volumes.docker("ps", "-a", "--format", "{{.Names}}").splitlines())
        for name in containers:
            if name in existing:
                volumes.docker("stop", name)
                volumes.docker("rm", name)
        volumes.remove_unused(names)


if __name__ == "__main__":
    main()
