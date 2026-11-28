#!/usr/bin/env python3
"""cargo_guard の実プロセス排他契約を検証する。"""

from pathlib import Path
import os
import hashlib
import shutil
import signal
import subprocess
import sys
import tempfile
import time


ROOT = Path(__file__).resolve().parents[1]
GUARD = ROOT / "scripts/maintenance/cargo_guard.py"


def fixture_guard() -> tuple[tempfile.TemporaryDirectory[str], Path, Path]:
    temporary = tempfile.TemporaryDirectory(prefix="kuc-cargo-guard-")
    root = Path(temporary.name)
    copied_guard = root / "scripts/maintenance/cargo_guard.py"
    copied_guard.parent.mkdir(parents=True)
    shutil.copy2(GUARD, copied_guard)
    shutil.copy2(GUARD.with_name("target_lease.py"), copied_guard.with_name("target_lease.py"))
    return temporary, root, copied_guard


def fixture_environment(root):
    environment = os.environ.copy()
    environment["CARGO_TARGET_DIR"] = str(root / "target")
    return environment


def standard_target_lease(root):
    if os.name == "nt":
        home = Path.home() / "AppData/Local/KatanA/target-leases"
    else:
        import pwd
        home = Path(pwd.getpwuid(os.getuid()).pw_dir) / ".cache/katana/target-leases"
    target = (root / "target").resolve()
    digest = hashlib.sha256(os.fsencode(os.path.normcase(str(target)))).hexdigest()
    return home / f"{digest}.lock"


def cleanup_fixture(temporary, root):
    standard_target_lease(root).unlink(missing_ok=True)
    temporary.cleanup()


def run_guard(guard: Path, root: Path, mode: str, *command: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [sys.executable, str(guard), mode, "--", *command],
        cwd=root,
        env=fixture_environment(root),
        text=True,
        capture_output=True,
        check=False,
    )


def wait_for_marker(marker: Path) -> None:
    deadline = time.monotonic() + 5.0
    while not marker.exists() and time.monotonic() < deadline:
        time.sleep(0.01)
    assert marker.exists(), f"producer did not signal readiness: {marker}"


def test_cleanup_refuses_active_producer_then_succeeds_after_release() -> None:
    temporary, root, guard = fixture_guard()
    try:
        ready = root / "producer-ready"
        child_pid = root / "producer-child-pid"
        marker = root / "cleanup-marker"
        producer = subprocess.Popen(
            [
                sys.executable,
                str(guard),
                "run",
                "--",
                sys.executable,
                "-c",
                "from pathlib import Path; import os, sys; Path(sys.argv[1]).write_text('ready'); Path(sys.argv[2]).write_text(str(os.getpid())); sys.stdin.buffer.read()",
                str(ready),
                str(child_pid),
            ],
            cwd=root,
            env=fixture_environment(root),
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        )
        try:
            wait_for_marker(ready)
            if os.name != "nt":
                assert_cleanup_lease_is_busy(standard_target_lease(root))
            cleanup = run_guard(
                guard,
                root,
                "clean",
                sys.executable,
                "-c",
                "from pathlib import Path; Path(__import__('sys').argv[1]).write_text('cleaned')",
                str(marker),
            )
            assert cleanup.returncode == 75, cleanup.stdout + cleanup.stderr
            assert not marker.exists(), "cleanup command ran while producer held the lock"

            assert producer.stdin is not None
            producer.stdin.close()
            assert producer.wait(timeout=5) == 0
            cleanup = run_guard(
                guard,
                root,
                "clean",
                sys.executable,
                "-c",
                "from pathlib import Path; Path(__import__('sys').argv[1]).write_text('cleaned')",
                str(marker),
            )
            assert cleanup.returncode == 0, cleanup.stdout + cleanup.stderr
            assert marker.read_text(encoding="utf-8") == "cleaned"
        finally:
            if producer.poll() is None:
                if producer.stdin is not None and not producer.stdin.closed:
                    producer.stdin.close()
                try:
                    producer.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    if child_pid.exists() and os.name != "nt":
                        try:
                            os.killpg(int(child_pid.read_text(encoding="utf-8")), signal.SIGKILL)
                        except ProcessLookupError:
                            pass
                    producer.kill()
                    producer.wait(timeout=5)
    finally:
        cleanup_fixture(temporary, root)


def test_run_propagates_child_exit_code() -> None:
    temporary, root, guard = fixture_guard()
    try:
        result = run_guard(guard, root, "run", sys.executable, "-c", "raise SystemExit(37)")
        assert result.returncode == 37, result.stdout + result.stderr
    finally:
        cleanup_fixture(temporary, root)


def test_signal_is_forwarded_to_a_running_child_process_group() -> None:
    if os.name == "nt":
        return
    temporary, root, guard = fixture_guard()
    try:
        ready = root / "signal-ready"
        child_pid = root / "signal-child-pid"
        producer = subprocess.Popen(
            [
                sys.executable,
                str(guard),
                "run",
                "--",
                sys.executable,
                "-c",
                "from pathlib import Path; import os, signal, sys; Path(sys.argv[1]).write_text('ready'); Path(sys.argv[2]).write_text(str(os.getpid())); signal.pause()",
                str(ready),
                str(child_pid),
            ],
            cwd=root,
            env=fixture_environment(root),
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        )
        try:
            wait_for_marker(ready)
            producer.send_signal(signal.SIGTERM)
            assert producer.wait(timeout=5) == 143
        finally:
            if producer.poll() is None:
                if child_pid.exists():
                    try:
                        os.killpg(int(child_pid.read_text(encoding="utf-8")), signal.SIGKILL)
                    except ProcessLookupError:
                        pass
                producer.kill()
                producer.wait(timeout=5)
    finally:
        cleanup_fixture(temporary, root)


def test_invalid_arguments_are_rejected() -> None:
    temporary, root, guard = fixture_guard()
    try:
        result = subprocess.run(
            [sys.executable, str(guard), "clean", "not-a-separator", "true"],
            cwd=root,
            env=fixture_environment(root),
            text=True,
            capture_output=True,
            check=False,
        )
        assert result.returncode == 2
        assert "usage: cargo_guard.py" in result.stderr
    finally:
        cleanup_fixture(temporary, root)


def assert_cleanup_lease_is_busy(path):
    import fcntl
    with path.open("a+b") as handle:
        try:
            fcntl.flock(handle, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            return
        raise AssertionError("independent cleanup acquired an active target lease")


def wait_for_guard_lock(root):
    import fcntl
    path = root / "tmp/maintenance/cargo-target.lock"
    deadline = time.monotonic() + 5.0
    while time.monotonic() < deadline:
        if path.exists():
            with path.open("a+b") as handle:
                try:
                    fcntl.flock(handle, fcntl.LOCK_EX | fcntl.LOCK_NB)
                except BlockingIOError:
                    return
        time.sleep(0.01)
    raise AssertionError("guard did not reach its target lease")


def test_external_target_lease_blocks_cleanup_and_delays_new_producer():
    if os.name == "nt":
        return
    import fcntl
    temporary, root, guard = fixture_guard()
    try:
        primed = run_guard(guard, root, "run", sys.executable, "-c", "pass")
        assert primed.returncode == 0, primed.stderr
        marker = root / "new-producer"
        with standard_target_lease(root).open("a+b") as external:
            fcntl.flock(external, fcntl.LOCK_EX)
            cleanup = run_guard(guard, root, "clean", sys.executable, "-c", "raise SystemExit(99)")
            assert cleanup.returncode == 75, cleanup.stdout + cleanup.stderr
            producer = subprocess.Popen([sys.executable, str(guard), "shared", "--", sys.executable, "-c",
                "from pathlib import Path; import sys; Path(sys.argv[1]).write_text('ran')", str(marker)],
                cwd=root, env=fixture_environment(root), stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
            try:
                wait_for_guard_lock(root)
                assert producer.poll() is None
                assert not marker.exists()
                fcntl.flock(external, fcntl.LOCK_UN)
                stdout, stderr = producer.communicate(timeout=5)
                assert producer.returncode == 0, stdout + stderr
                assert marker.read_text() == "ran"
            finally:
                if producer.poll() is None:
                    producer.terminate()
                    producer.wait(timeout=5)
    finally:
        cleanup_fixture(temporary, root)


def test_child_keeps_target_lease_if_guard_is_killed():
    if os.name == "nt":
        return
    import fcntl
    temporary, root, guard = fixture_guard()
    producer = None
    child_released = False
    child_pid = root / "orphan-child-pid"
    try:
        ready = root / "orphan-ready"
        producer = subprocess.Popen([sys.executable, str(guard), "shared", "--", sys.executable, "-c",
            "from pathlib import Path; import os,sys; Path(sys.argv[1]).write_text('ready'); Path(sys.argv[2]).write_text(str(os.getpid())); sys.stdin.buffer.read()",
            str(ready), str(child_pid)], cwd=root, env=fixture_environment(root), stdin=subprocess.PIPE,
            stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        wait_for_marker(ready)
        producer.kill()
        producer.wait(timeout=5)
        assert_cleanup_lease_is_busy(standard_target_lease(root))
        producer.stdin.close()
        with standard_target_lease(root).open("a+b") as external:
            deadline = time.monotonic() + 5.0
            while True:
                try:
                    fcntl.flock(external, fcntl.LOCK_EX | fcntl.LOCK_NB)
                    child_released = True
                    break
                except BlockingIOError:
                    assert time.monotonic() < deadline, "child did not release its target lease"
                    time.sleep(0.01)
    finally:
        if producer is not None:
            if producer.stdin is not None and not producer.stdin.closed:
                producer.stdin.close()
            if producer.poll() is None:
                producer.terminate()
                producer.wait(timeout=5)
        if child_pid.exists() and not child_released:
            try:
                os.killpg(int(child_pid.read_text()), signal.SIGKILL)
            except ProcessLookupError:
                pass
        cleanup_fixture(temporary, root)


def start_waiting_run(guard, root, marker):
    return subprocess.Popen(
        [sys.executable, str(guard), "shared", "--", sys.executable, "-c",
         "from pathlib import Path; import sys; Path(sys.argv[1]).write_text('ready'); sys.stdin.buffer.read()",
         str(marker)],
        cwd=root, env=fixture_environment(root), stdin=subprocess.PIPE,
        stdout=subprocess.PIPE, stderr=subprocess.PIPE,
    )


def test_posix_runs_share_lease_and_cleanup_waits_for_every_reader():
    if os.name == "nt":
        return
    temporary, root, guard = fixture_guard()
    producers = []
    try:
        for index in range(2):
            ready = root / f"reader-{index}"
            producer = start_waiting_run(guard, root, ready)
            producers.append(producer)
            wait_for_marker(ready)
        for producer in producers:
            blocked = run_guard(guard, root, "clean", sys.executable, "-c", "pass")
            assert blocked.returncode == 75, blocked.stdout + blocked.stderr
            producer.stdin.close()
            assert producer.wait(timeout=5) == 0
        released = run_guard(guard, root, "clean", sys.executable, "-c", "pass")
        assert released.returncode == 0, released.stdout + released.stderr
    finally:
        for producer in producers:
            if producer.stdin is not None and not producer.stdin.closed:
                producer.stdin.close()
            if producer.poll() is None:
                producer.terminate()
                producer.wait(timeout=5)
        cleanup_fixture(temporary, root)


if __name__ == "__main__":
    test_cleanup_refuses_active_producer_then_succeeds_after_release()
    test_run_propagates_child_exit_code()
    signal_tests = 0
    if os.name != "nt":
        test_signal_is_forwarded_to_a_running_child_process_group()
        signal_tests = 1
    test_posix_runs_share_lease_and_cleanup_waits_for_every_reader()
    test_invalid_arguments_are_rejected()
    test_external_target_lease_blocks_cleanup_and_delays_new_producer()
    test_child_keeps_target_lease_if_guard_is_killed()
    print(f"cargo guard tests: {3 + signal_tests + 3 * int(os.name != 'nt')} passed")
