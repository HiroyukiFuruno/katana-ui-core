from __future__ import annotations
import re


MANIFEST_PATH = "Cargo.toml"
LOCK_PATH = "Cargo.lock"
VERSION_PATHS = (
    ("workspace", "package", "version"),
    ("workspace", "dependencies", "katana-ui-core", "version"),
)
LOCK_PACKAGES = (
    "katana-ui-core",
    "katana-ui-core-native-ime-evidence",
    "katana-ui-core-storybook",
)
SEMVER = re.compile(r"(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)")
RUNTIME_VERSION_TOKEN = b"CARGO_PKG_VERSION"
RUNTIME_VERSION_NON_PRODUCT_PATHS = frozenset((
    "scripts/release/metadata_evidence.py",
    "scripts/release/metadata_evidence_context.py",
    "scripts/release/metadata_evidence_metadata_only_failures.py",
    "scripts/test_metadata_evidence.py",
))
