#!/usr/bin/env python3
"""KUC coverageだけのキャッシュ容量と参照状態を管理する。"""
import argparse
import json
import os
import subprocess
from contextlib import contextmanager
from datetime import datetime, timedelta, timezone
from pathlib import Path

OWNED = ("kuc-coverage-target", "kuc-coverage-cargo-registry")
OWNED_PREFIXES = ("kuc-coverage-target-",)
USAGE = Path(__file__).resolve().parents[2] / "tmp/maintenance/coverage-volume-usage.json"
USAGE_LOCK = USAGE.with_suffix(".lock")
ACTIVE_GRACE = timedelta(hours=6)


def docker(*args):
    return subprocess.run(["docker", *args], check=True, text=True, capture_output=True).stdout


def managed_names() -> tuple[str, ...]:
    existing = set(docker("volume", "ls", "--format", "{{.Name}}").splitlines())
    return tuple(sorted(name for name in existing if name in OWNED or name.startswith(OWNED_PREFIXES)))


def inventory(names=None):
    if names is None:
        names = managed_names()
    existing = set(docker("volume", "ls", "--format", "{{.Name}}").splitlines())
    sizes = {row["Name"]: row["Size"] for row in json.loads(docker("system", "df", "-v", "--format", "{{json .Volumes}}")) or []}
    usage = json.loads(USAGE.read_text()) if USAGE.exists() else {}
    return [{"name": name, "size": sizes.get(name, "unknown"),
             "references": docker("ps", "-a", "--filter", f"volume={name}", "--format", "{{.ID}}").splitlines(),
             "last_used": usage.get(name, "unknown")} for name in names if name in existing]


def remove_unused(names=None, allow_preserved=False, allow_active=False, allow_unknown=False):
    removed = []
    with usage_update() as usage:
        for row in inventory(names):
            if row["name"] in OWNED and row["name"] != "kuc-coverage-target":
                # The registry cache is shared by concurrent coverage owners;
                # reference enumeration cannot prove another pending run absent.
                continue
            state = usage.get(row["name"])
            if not allow_unknown and state is None and row["name"].startswith("kuc-coverage-target-"):
                # Unknown lifecycle state may mean evidence was not persisted.
                continue
            if not allow_preserved and isinstance(state, dict):
                if state.get("state") == "preserved":
                    continue
                if state.get("state") == "active" and not allow_active:
                    # An owner may have failed while persisting preservation;
                    # automatic cleanup must never destroy unknown evidence.
                    continue
                if state.get("state") == "active" and allow_active:
                    owner_pid = state.get("owner_pid")
                    owner_start = state.get("owner_start")
                    if owner_pid:
                        try:
                            pid_alive = os.kill(int(owner_pid), 0) is None
                        except PermissionError:
                            # EPERM means the process exists but cannot be probed.
                            pid_alive = True
                        except (OSError, ValueError):
                            pid_alive = False
                        current_start = process_start_token(int(owner_pid))
                        if pid_alive and (current_start is None or current_start == owner_start):
                            continue
                    observed = state.get("observed_at", "")
                    try:
                        age = datetime.now(timezone.utc) - datetime.fromisoformat(observed)
                    except (TypeError, ValueError):
                        age = timedelta(0)
                    if age < ACTIVE_GRACE:
                        # The owner may be between mark-used and container start;
                        # an unreferenced active target is never removed in that window.
                        continue
            if not row["references"]:
                # Docker自身も参照中のvolume削除を拒否する。forceは使用しない。
                docker("volume", "rm", row["name"])
                removed.append(row["name"])
                usage.pop(row["name"], None)
    return removed


def process_start_token(pid: int) -> str | None:
    try:
        stat = Path(f"/proc/{pid}/stat").read_text()
        return stat.rsplit(") ", 1)[1].split()[19]
    except (OSError, ValueError, IndexError):
        try:
            result = subprocess.run(["ps", "-o", "lstart=", "-p", str(pid)], check=True, text=True, capture_output=True)
            value = result.stdout.strip()
            return value or None
        except (OSError, subprocess.CalledProcessError):
            return None


@contextmanager
def usage_update():
    USAGE.parent.mkdir(parents=True, exist_ok=True)
    with USAGE_LOCK.open("a+b") as lock:
        if os.name == "nt":
            import msvcrt
            lock.seek(0)
            if not lock.read(1):
                lock.write(b"\0")
                lock.flush()
            lock.seek(0)
            msvcrt.locking(lock.fileno(), msvcrt.LK_LOCK, 1)
        else:
            import fcntl
            fcntl.flock(lock, fcntl.LOCK_EX)
        usage = json.loads(USAGE.read_text()) if USAGE.exists() else {}
        yield usage
        temporary = USAGE.with_name(f"{USAGE.name}.{os.getpid()}.tmp")
        temporary.write_text(json.dumps(usage) + "\n")
        temporary.replace(USAGE)
        if os.name == "nt":
            lock.seek(0)
            msvcrt.locking(lock.fileno(), msvcrt.LK_UNLCK, 1)
        else:
            fcntl.flock(lock, fcntl.LOCK_UN)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("preview", "remove-unused", "mark-used", "mark-preserved", "reclaim-preserved", "reclaim-active", "reclaim-unknown", "forget"))
    parser.add_argument("names", nargs="*")
    parser.add_argument("--owner-pid", type=int, default=None)
    mode = parser.parse_args().mode
    if mode in ("mark-used", "mark-preserved", "forget"):
        requested = tuple(parser.parse_args().names)
        names = requested or tuple(name for name in managed_names() if name in OWNED)
        now = datetime.now(timezone.utc).isoformat()
        with usage_update() as usage:
            for name in names:
                if mode == "forget":
                    usage.pop(name, None)
                elif mode == "mark-preserved":
                    usage[name] = {"state": "preserved", "observed_at": now}
                else:
                    if not (isinstance(usage.get(name), dict) and usage[name].get("state") == "preserved"):
                        state = {"state": "active", "observed_at": now}
                        if parser.parse_args().owner_pid:
                            state["owner_pid"] = parser.parse_args().owner_pid
                            state["owner_start"] = process_start_token(parser.parse_args().owner_pid)
                        usage[name] = state
    elif mode == "reclaim-preserved":
        usage = json.loads(USAGE.read_text()) if USAGE.exists() else {}
        names = tuple(parser.parse_args().names) or tuple(name for name, state in usage.items() if isinstance(state, dict) and state.get("state") == "preserved")
        removed = remove_unused(names, allow_preserved=True)
        if removed:
            with usage_update() as current:
                for name in removed:
                    current.pop(name, None)
        print(json.dumps(removed, ensure_ascii=False, indent=2))
    elif mode == "reclaim-active":
        usage = json.loads(USAGE.read_text()) if USAGE.exists() else {}
        names = tuple(parser.parse_args().names) or tuple(name for name, state in usage.items() if isinstance(state, dict) and state.get("state") == "active")
        removed = remove_unused(names, allow_active=True)
        if removed:
            with usage_update() as current:
                for name in removed:
                    current.pop(name, None)
        print(json.dumps(removed, ensure_ascii=False, indent=2))
    elif mode == "reclaim-unknown":
        names = tuple(parser.parse_args().names)
        if not names:
            parser.error("reclaim-unknown requires explicit volume names")
        removed = remove_unused(names, allow_active=True, allow_preserved=True, allow_unknown=True)
        print(json.dumps(removed, ensure_ascii=False, indent=2))
    else:
        print(json.dumps(remove_unused() if mode == "remove-unused" else inventory(), ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
