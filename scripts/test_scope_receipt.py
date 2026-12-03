from __future__ import annotations

import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import tempfile

path = Path(__file__).with_name("release") / "scope_receipt.py"
spec = importlib.util.spec_from_file_location("scope_receipt", path)
assert spec and spec.loader
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)

base = "a" * 40
head = "b" * 40
valid = module.receipt("owner/repo", base, head, "17", "2", "synchronize", "2026-12-03T00:00:00Z", "release-metadata", "skipped", "success", "pending")
assert valid["head_sha"] == head
with tempfile.TemporaryDirectory() as directory:
    path = Path(directory) / "scope.json"
    path.write_text(json.dumps(valid), encoding="utf-8")
    assert module.verify(path, "owner/repo", base, head, "17", "2", "synchronize", "2026-12-03T00:00:00Z") == "release-metadata"
    command = [sys.executable, str(Path(__file__).with_name("release") / "scope_receipt.py"), "--verify", str(path), "--repository", "owner/repo", "--base-sha", base, "--head-sha", head, "--run-id", "17", "--run-attempt", "2", "--event-action", "synchronize", "--event-updated-at", "2026-12-03T00:00:00Z"]
    assert subprocess.run(command, check=True, capture_output=True, text=True).stdout.strip() == "release-metadata"
    for event in (("reopened", "2026-12-03T00:00:00Z"), ("synchronize", "2026-12-03T00:00:01Z")):
        assert subprocess.run([*command[:-2], "--event-action", event[0], "--event-updated-at", event[1]], capture_output=True, text=True).returncode != 0
for change in (
    {"preflight_result": "failure"},
    {"full_result": "success"},
    {"scoped_result": "failure"},
):
    values = {"repository": "owner/repo", "base_sha": base, "head_sha": head, "run_id": "17", "run_attempt": "2", "event_action": "synchronize", "event_updated_at": "2026-12-03T00:00:00Z", "scope": "release-metadata", "full_result": "skipped", "scoped_result": "success", "preflight_result": "pending"}
    values.update(change)
    try:
        module.receipt(**values)
    except ValueError:
        pass
    else:
        raise AssertionError(f"accepted invalid receipt: {change}")
print("scope receipt tests passed")
