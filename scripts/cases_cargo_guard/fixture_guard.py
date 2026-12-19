from pathlib import Path
import os
import hashlib
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from .context import GUARD


def fixture_guard() -> tuple[tempfile.TemporaryDirectory[str], Path, Path]:
    temporary = tempfile.TemporaryDirectory(prefix="kuc-cargo-guard-")
    root = Path(temporary.name)
    copied_guard = root / "scripts/maintenance/cargo_guard.py"
    copied_guard.parent.mkdir(parents=True)
    source = GUARD.read_text()
    global_root = 'KUC_HEAVY_LEASE_ROOT = Path.home() / ".cache/katana/heavy-workload"'
    assert global_root in source
    source = source.replace(global_root, f'KUC_HEAVY_LEASE_ROOT = Path({str(root / "shared-heavy")!r})')
    copied_guard.write_text(source)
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
    heavy = (root / "shared-heavy").resolve()
    digest = hashlib.sha256(os.fsencode(os.path.normcase(str(heavy)))).hexdigest()
    (standard_target_lease(root).parent / f"{digest}.lock").unlink(missing_ok=True)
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
