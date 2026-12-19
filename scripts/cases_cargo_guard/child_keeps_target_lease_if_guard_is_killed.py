import os
import shutil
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


def test_heavy_admission_refuses_active_target_without_touching_evidence():
    temporary, root, guard = fixture_guard()
    producer = None
    try:
        evidence = root / "evidence.txt"
        evidence.write_text("preserve")
        ready = root / "active"
        producer = start_waiting_run(guard, root, ready)
        wait_for_marker(ready)
        marker = root / "must-not-run"
        blocked = run_guard(guard, root, "try-run", sys.executable, "-c",
                            "from pathlib import Path; import sys; Path(sys.argv[1]).write_text('ran')", str(marker))
        assert blocked.returncode == 75, blocked.stdout + blocked.stderr
        assert "resource admission refused" in blocked.stderr
        assert not marker.exists()
        assert evidence.read_text() == "preserve"
        producer.stdin.close()
        assert producer.wait(timeout=5) == 0
        admitted = run_guard(guard, root, "try-run", sys.executable, "-c", "pass")
        assert admitted.returncode == 0, admitted.stdout + admitted.stderr
    finally:
        if producer is not None and producer.poll() is None:
            producer.terminate()
            producer.wait(timeout=5)
        cleanup_fixture(temporary, root)


def test_heavy_admission_excludes_other_roots_and_targets():
    temporary, root, guard = fixture_guard()
    second = root / "other-repo"
    other_guard = second / "scripts/maintenance/cargo_guard.py"
    other_guard.parent.mkdir(parents=True)
    shutil.copy2(guard, other_guard)
    shutil.copy2(guard.with_name("target_lease.py"), other_guard.with_name("target_lease.py"))
    producer = None
    try:
        ready = root / "heavy-ready"
        producer = subprocess.Popen(
            [sys.executable, str(guard), "try-run", "--", sys.executable, "-c",
             "from pathlib import Path; import sys; Path(sys.argv[1]).touch(); sys.stdin.buffer.read()", str(ready)],
            cwd=root, env=fixture_environment(root), stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
        )
        wait_for_marker(ready)
        blocked = run_guard(other_guard, second, "try-run", sys.executable, "-c", "pass")
        assert blocked.returncode == 75, blocked.stdout + blocked.stderr
        producer.stdin.close()
        assert producer.wait(timeout=5) == 0
        admitted = run_guard(other_guard, second, "try-run", sys.executable, "-c", "pass")
        assert admitted.returncode == 0, admitted.stdout + admitted.stderr
    finally:
        if producer is not None and producer.poll() is None:
            producer.terminate()
            producer.wait(timeout=5)
        standard_target_lease(second).unlink(missing_ok=True)
        cleanup_fixture(temporary, root)
