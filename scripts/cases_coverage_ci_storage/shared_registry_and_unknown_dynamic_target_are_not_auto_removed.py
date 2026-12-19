from __future__ import annotations
import json
import os
from pathlib import Path
import tempfile
from unittest.mock import patch
from .context import VOLUMES


class SharedRegistryAndUnknownDynamicTargetAreNotAutoRemovedMethods:
    def test_shared_registry_and_unknown_dynamic_target_are_not_auto_removed(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            usage = root / "usage.json"
            lock = root / "usage.lock"
            usage.write_text("{}")
            removed: list[str] = []
            def fake_docker(*args: str) -> str:
                if args[:3] == ("volume", "ls", "--format"):
                    return "kuc-coverage-cargo-registry\nkuc-coverage-target-unknown\n"
                if args[:3] == ("system", "df", "-v"):
                    return "[]"
                if args[:2] == ("volume", "rm"):
                    removed.append(args[2])
                return ""
            with patch.object(VOLUMES, "USAGE", usage), patch.object(VOLUMES, "USAGE_LOCK", lock), patch.object(VOLUMES, "docker", fake_docker):
                self.assertEqual(VOLUMES.remove_unused(), [])
            self.assertEqual(removed, [])

    def test_active_owner_is_protected_during_mark_and_container_start_race(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            usage = root / "usage.json"
            lock = root / "usage.lock"
            from datetime import datetime, timezone
            usage.write_text(json.dumps({"kuc-coverage-target-race": {"state": "active", "observed_at": datetime.now(timezone.utc).isoformat()}}))
            def fake_docker(*args: str) -> str:
                if args[:3] == ("volume", "ls", "--format"):
                    return "kuc-coverage-target-race\n"
                if args[:3] == ("system", "df", "-v"):
                    return "[]"
                return ""
            with patch.object(VOLUMES, "USAGE", usage), patch.object(VOLUMES, "USAGE_LOCK", lock), patch.object(VOLUMES, "docker", fake_docker):
                self.assertEqual(VOLUMES.remove_unused(), [])

    def test_stale_active_orphan_can_be_reclaimed_after_owner_grace(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            usage = root / "usage.json"
            lock = root / "usage.lock"
            from datetime import datetime, timedelta, timezone
            old = (datetime.now(timezone.utc) - timedelta(hours=7)).isoformat()
            usage.write_text(json.dumps({"kuc-coverage-target-orphan": {"state": "active", "observed_at": old}}))
            removed: list[str] = []
            def fake_docker(*args: str) -> str:
                if args[:3] == ("volume", "ls", "--format"):
                    return "kuc-coverage-target-orphan\n"
                if args[:3] == ("system", "df", "-v"):
                    return "[]"
                if args[:2] == ("ps", "-a"):
                    return ""
                if args[:2] == ("volume", "rm"):
                    removed.append(args[2])
                return ""
            with patch.object(VOLUMES, "USAGE", usage), patch.object(VOLUMES, "USAGE_LOCK", lock), patch.object(VOLUMES, "docker", fake_docker):
                self.assertEqual(VOLUMES.remove_unused(), [])
                self.assertEqual(VOLUMES.remove_unused(("kuc-coverage-target-orphan",), allow_active=True), ["kuc-coverage-target-orphan"])
            self.assertEqual(removed, ["kuc-coverage-target-orphan"])

    def test_active_owner_pid_and_start_token_protect_running_volume(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            usage = root / "usage.json"
            lock = root / "usage.lock"
            pid = os.getpid()
            token = VOLUMES.process_start_token(pid)
            usage.write_text(json.dumps({"kuc-coverage-target-live": {"state": "active", "owner_pid": pid, "owner_start": token, "observed_at": "2000-01-01T00:00:00+00:00"}}))
            def fake_docker(*args: str) -> str:
                if args[:3] == ("volume", "ls", "--format"):
                    return "kuc-coverage-target-live\n"
                if args[:3] == ("system", "df", "-v"):
                    return "[]"
                return ""
            with patch.object(VOLUMES, "USAGE", usage), patch.object(VOLUMES, "USAGE_LOCK", lock), patch.object(VOLUMES, "docker", fake_docker):
                self.assertEqual(VOLUMES.remove_unused(), [])

    def test_owner_probe_failure_is_safe_and_keeps_active_volume(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            usage = root / "usage.json"
            lock = root / "usage.lock"
            usage.write_text(json.dumps({"kuc-coverage-target-probe": {"state": "active", "owner_pid": os.getpid(), "owner_start": "unavailable", "observed_at": "2000-01-01T00:00:00+00:00"}}))
            def fake_docker(*args: str) -> str:
                if args[:3] == ("volume", "ls", "--format"):
                    return "kuc-coverage-target-probe\n"
                if args[:3] == ("system", "df", "-v"):
                    return "[]"
                return ""
            with patch.object(VOLUMES, "USAGE", usage), patch.object(VOLUMES, "USAGE_LOCK", lock), patch.object(VOLUMES, "docker", fake_docker), patch.object(VOLUMES, "process_start_token", return_value=None):
                self.assertEqual(VOLUMES.remove_unused(), [])
