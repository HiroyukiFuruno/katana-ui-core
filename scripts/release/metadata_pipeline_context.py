from __future__ import annotations
import re


ARTIFACT_NAME = "kuc-release-check-evidence"
METADATA_ARTIFACT_NAME = "kuc-release-metadata-attestation"
PARENT_WORKFLOW = ".github/workflows/release-preflight.yml"
SHA = re.compile(r"^[0-9a-f]{40,64}$")
LOCK_PACKAGES = (
    "katana-ui-core",
    "katana-ui-core-native-ime-evidence",
    "katana-ui-core-storybook",
)
METADATA_ONLY_PATHS = frozenset(("Cargo.toml", "Cargo.lock"))
