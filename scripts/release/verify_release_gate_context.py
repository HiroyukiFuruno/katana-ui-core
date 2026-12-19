from __future__ import annotations
import re


SCHEMA_VERSION = 1
SHA_RE = re.compile(r"^[0-9a-f]{40,64}$")
