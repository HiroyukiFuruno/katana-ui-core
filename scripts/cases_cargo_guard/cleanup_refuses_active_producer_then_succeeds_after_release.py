import os
import signal
import subprocess
import sys
import time
from .fixture_guard import (
    assert_cleanup_lease_is_busy,
    cleanup_fixture,
    fixture_environment,
    fixture_guard,
    run_guard,
    standard_target_lease,
    wait_for_marker,
)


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
