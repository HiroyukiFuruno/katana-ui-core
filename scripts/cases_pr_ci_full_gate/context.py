from __future__ import annotations



REQUIRED_WORKFLOWS = (
    ".github/workflows/test-and-build.yml",
    ".github/workflows/native-ime-contract.yml",
    ".github/workflows/release-preflight.yml",
)
OS_MATRIX = "os: [macos-latest, ubuntu-24.04, windows-latest]"
