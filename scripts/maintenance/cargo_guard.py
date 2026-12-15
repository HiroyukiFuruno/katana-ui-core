#!/usr/bin/env python3
"""Cargo生成物の検査と整理を同じ排他境界で実行する。"""

from pathlib import Path
from contextlib import ExitStack
from target_lease import TargetLease
import errno
import os
import ntpath
import signal
import shutil
import subprocess
import sys
import time

KUC_HEAVY_LEASE_ROOT = Path.home() / ".cache/katana/heavy-workload"


def resolve_windows_command(command: list[str], environment: dict[str, str], git: str | None, bash: str | None) -> list[str]:
    if not command or command[0].lower() not in ("bash", "bash.exe"):
        return command
    candidates = []
    windows_environment = {name.upper(): value for name, value in environment.items()}
    for name, suffix in (("PROGRAMFILES", "Git/bin/bash.exe"), ("PROGRAMFILES(X86)", "Git/bin/bash.exe"),
                         ("LOCALAPPDATA", "Programs/Git/bin/bash.exe")):
        if windows_environment.get(name):
            candidates.append(Path(windows_environment[name]) / suffix)
    if git:
        candidates.append(Path(git).resolve().parent.parent / "bin/bash.exe")
    for candidate in candidates:
        if candidate.is_file():
            return [str(candidate), *command[1:]]
    if bash and "\\windows\\system32\\" not in ntpath.normcase(bash).replace("/", "\\"):
        return [bash, *command[1:]]
    raise FileNotFoundError("Git Bash or another non-WSL bash executable is required")


class CargoGuard:
    def __init__(self, root: Path):
        self.root = root
        self.path = root / "tmp/maintenance/cargo-target.lock"

    @staticmethod
    def lock(file, blocking: bool, exclusive: bool = True) -> None:
        if os.name == "nt":
            import msvcrt

            file.seek(0)
            if not file.read(1):
                file.write(b"\0")
                file.flush()
            file.seek(0)
            while True:
                try:
                    msvcrt.locking(file.fileno(), msvcrt.LK_NBLCK, 1)
                    return
                except OSError as error:
                    if not blocking or error.errno not in (errno.EACCES, errno.EAGAIN):
                        raise
                    file.seek(0)
                    time.sleep(0.1)
        else:
            import fcntl

            fcntl.flock(file, (fcntl.LOCK_EX if exclusive else fcntl.LOCK_SH) | (0 if blocking else fcntl.LOCK_NB))

    def run(self, command: list[str], cleanup: bool, shared: bool = False, admission: bool = False) -> int:
        self.path.parent.mkdir(parents=True, exist_ok=True)
        with ExitStack() as stack:
            lock = stack.enter_context(self.path.open("a+b"))
            os.set_inheritable(lock.fileno(), False)
            try:
                self.lock(lock, blocking=not (cleanup or admission), exclusive=cleanup or not shared)
                target_lease = stack.enter_context(TargetLease(self.root, command, self.lock, cleanup or admission))
                heavy_lease = None
                if admission:
                    heavy_lease = stack.enter_context(TargetLease(self.root, [], self.lock, True, target=KUC_HEAVY_LEASE_ROOT))
            except (BlockingIOError, OSError) as error:
                if (cleanup or admission) and getattr(error, "errno", None) in (
                    errno.EACCES,
                    errno.EAGAIN,
                    errno.EWOULDBLOCK,
                ):
                    operation = "resource admission" if admission else "cleanup"
                    print(f"KUC {operation} refused: an active Cargo operation holds a lock or target lease ({self.path})", file=sys.stderr)
                    return 75
                raise error
            child: subprocess.Popen[bytes] | None = None
            pending_signals: list[int] = []
            def forward(signum, _frame):
                if child is None:
                    pending_signals.append(signum)
                elif child.poll() is None:
                    if os.name == "nt":
                        child.terminate()
                    else:
                        try:
                            os.killpg(child.pid, signum)
                        except ProcessLookupError:
                            pass

            signals = [signal.SIGINT, signal.SIGTERM]
            if os.name == "posix":
                signals.append(signal.SIGHUP)
            previous = {number: signal.signal(number, forward) for number in signals}
            try:
                if os.name == "nt":
                    command = resolve_windows_command(command, dict(os.environ), shutil.which("git.exe"), shutil.which("bash"))
                descriptors = (target_lease.handle.fileno(),)
                if heavy_lease is not None:
                    descriptors += (heavy_lease.handle.fileno(),)
                inherited = {"pass_fds": descriptors} if os.name != "nt" else {}
                child = subprocess.Popen(command, start_new_session=os.name != "nt", **inherited)
                for signum in pending_signals:
                    forward(signum, None)
                code = child.wait()
                return code if code >= 0 else 128 - code
            finally:
                for number, handler in previous.items():
                    signal.signal(number, handler)


def main() -> int:
    if len(sys.argv) < 4 or sys.argv[1] not in ("run", "shared", "clean", "try-run") or sys.argv[2] != "--":
        print("usage: cargo_guard.py run|shared|clean|try-run -- COMMAND [ARGS...]", file=sys.stderr)
        return 2
    return CargoGuard(Path(__file__).resolve().parents[2]).run(
        sys.argv[3:], cleanup=sys.argv[1] == "clean", shared=sys.argv[1] == "shared", admission=sys.argv[1] == "try-run"
    )


if __name__ == "__main__":
    sys.exit(main())
