"""Cargo targetの外側に置く共有leaseで、検査と整理を排他する。"""

import hashlib
import os
from pathlib import Path
import stat


def target_directory(root, command):
    target = os.environ.get("CARGO_TARGET_DIR")
    for index, argument in enumerate(command):
        if argument == "--target-dir" and index + 1 < len(command):
            target = command[index + 1]
        elif argument.startswith("--target-dir="):
            target = argument.split("=", 1)[1]
    path = Path(target).expanduser() if target else root / "target"
    return path.resolve()


def lease_path(target):
    if os.name == "nt":
        directory = Path.home() / "AppData/Local/KatanA/target-leases"
    else:
        import pwd

        directory = Path(pwd.getpwuid(os.getuid()).pw_dir) / ".cache/katana/target-leases"
    directory.mkdir(parents=True, mode=0o700, exist_ok=True)
    metadata = directory.lstat()
    if not stat.S_ISDIR(metadata.st_mode) or directory.is_symlink():
        raise OSError("target lease directory must be a real directory")
    if os.name != "nt" and (metadata.st_uid != os.getuid() or stat.S_IMODE(metadata.st_mode) != 0o700):
        raise OSError("target lease directory owner or mode is unsafe")
    key = hashlib.sha256(os.fsencode(os.path.normcase(str(target)))).hexdigest()
    return directory / f"{key}.lock"


class TargetLease:
    def __init__(self, root, command, lock, cleanup, target=None):
        self.path = lease_path(target if target is not None else target_directory(root, command))
        self.lock = lock
        self.cleanup = cleanup
        self.handle = None

    def __enter__(self):
        if self.path.is_symlink():
            raise OSError("target lease must not be a symlink")
        flags = os.O_CREAT | os.O_RDWR | getattr(os, "O_NOFOLLOW", 0) | getattr(os, "O_CLOEXEC", 0)
        descriptor = os.open(self.path, flags, 0o600)
        self.handle = os.fdopen(descriptor, "a+b")
        try:
            metadata = os.fstat(descriptor)
            entry = self.path.lstat()
            if not stat.S_ISREG(entry.st_mode) or (entry.st_dev, entry.st_ino) != (metadata.st_dev, metadata.st_ino):
                raise OSError("target lease changed while opening")
            if not stat.S_ISREG(metadata.st_mode) or metadata.st_nlink != 1:
                raise OSError("target lease must be a private regular file")
            if os.name != "nt" and (metadata.st_uid != os.getuid() or stat.S_IMODE(metadata.st_mode) != 0o600):
                raise OSError("target lease file owner or mode is unsafe")
            os.set_inheritable(descriptor, False)
            self.lock(self.handle, blocking=not self.cleanup, exclusive=self.cleanup)
        except BaseException:
            self.handle.close()
            raise
        return self

    def __exit__(self, *_):
        self.handle.close()
