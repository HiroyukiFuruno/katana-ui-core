from __future__ import annotations
import re


SHA = re.compile(r"^[0-9a-f]{40}$")
CPU_LIMIT = "4.0"
CPU_MAX = "400000 100000"
MEMORY_LIMIT = "12g"
MEMORY_MAX_BYTES = 12 * 1024 * 1024 * 1024
MEMORY_HEADROOM_BYTES = 1024 * 1024 * 1024
