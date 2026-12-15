#!/usr/bin/env python3
"""Enter the repository Cargo guard before creating a temporary target."""
import os
from pathlib import Path
import sys

SCRIPTS = Path(__file__).resolve().parent
GUARD = [sys.executable, "-B", str(SCRIPTS / "maintenance/cargo_guard.py"), "run", "--"]


if __name__ == "__main__":
    # 中間プロセスを残さず、中断シグナルは既存の guard が受け取る。
    os.execv(sys.executable, [*GUARD, sys.executable, "-B", str(SCRIPTS / "dev_cargo_task.py"), *sys.argv[1:]])
