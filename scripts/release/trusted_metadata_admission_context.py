from __future__ import annotations
import re


WORKFLOW_PATH = ".github/workflows/metadata-attestation-admission.yml"
ARTIFACT_KIND = "trusted-release-metadata-attestation"
ARTIFACT_NAME = "kuc-trusted-metadata-attestation"
SHA = re.compile(r"^[0-9a-f]{40,64}$")
DIGEST = re.compile(r"^[0-9a-f]{64}$")
METADATA_PATHS = ("Cargo.toml", "Cargo.lock")
