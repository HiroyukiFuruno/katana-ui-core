#!/usr/bin/env python3
"""現在のrelease readinessとその回帰検査を同じ候補ソースで実行する。"""

from pathlib import Path
import subprocess
import sys


root = Path(__file__).resolve().parent.parent
checker = root / "scripts/assert-kuc-release-readiness.py"
for args in (("--self-test",), ()):
    subprocess.run((sys.executable, str(checker), *args), cwd=root, check=True)
