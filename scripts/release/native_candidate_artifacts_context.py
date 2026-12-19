from __future__ import annotations
import re


MANIFEST_NAME = "native-candidate-manifest.json"
BINARY_NAMES = ("katana-ui-core-native-ime-evidence", "kuc-native-ime-verify")
REQUIRED_RUNNERS = ("macos-latest", "ubuntu-24.04", "windows-latest")
WORKFLOW_PATH = ".github/workflows/release-preflight.yml"
SHA_RE = re.compile(r"^[0-9a-f]{40,64}$")
