from __future__ import annotations
import argparse
import os
import subprocess
import sys
from pathlib import Path
from verify_release_target_no_stable_release_error import (
    NoStableReleaseError,
    StableVersion,
    github_release_payload,
    github_stable_version_from_payload,
    parse_args,
)


def latest_stable_version_from_tags(target: StableVersion, remote: str) -> StableVersion | None:
    subprocess.run(
        ["git", "fetch", "--quiet", "--tags", remote],
        check=False,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    result = subprocess.run(
        ["git", "tag", "--list", "v[0-9]*.[0-9]*.[0-9]*"],
        check=True,
        text=True,
        stdout=subprocess.PIPE,
    )
    versions: list[StableVersion] = []
    for line in result.stdout.splitlines():
        try:
            version = StableVersion.parse(line)
        except ValueError:
            continue
        if version < target:
            versions.append(version)
    if not versions:
        return None
    return max(versions)


def latest_stable_version(target: StableVersion, args: argparse.Namespace) -> StableVersion | None:
    if args.latest_version:
        return StableVersion.parse(args.latest_version)

    try:
        payload = github_release_payload(args)
    except NoStableReleaseError:
        print("No previous stable release found; accepting first release.", file=sys.stderr)
        return None
    except RuntimeError as error_from_api:
        fallback = latest_stable_version_from_tags(target, args.remote)
        if fallback is None:
            raise error_from_api
        print(
            f"Fallback to local tags for release-line resolution: {fallback.tag()} "
            "(GitHub release API unavailable).",
            file=sys.stderr,
        )
        return fallback
    latest = github_stable_version_from_payload(payload, target)
    if latest is None:
        if args.github_releases_json:
            return None
        fallback = latest_stable_version_from_tags(target, args.remote)
        if fallback is None:
            print("No previous stable release found; accepting first release.", file=sys.stderr)
            return None
        print(
            f"Fallback to local tags for release-line resolution: {fallback.tag()} "
            "(no stable GitHub payload).",
            file=sys.stderr,
        )
        return fallback
    return latest


def fail(message: str) -> int:
    print(f"Release target sanity check failed: {message}", file=sys.stderr)
    print(
        "If this is an intentional corrective release, stop and get explicit user confirmation. "
        "Then rerun with KUC_RELEASE_ALLOW_VERSION_LINE_OVERRIDE=1 or add docs/release/vX.Y.Z.md "
        "that documents the corrective release reason.",
        file=sys.stderr,
    )
    return 1


def corrective_release_note_path(root: Path, target: StableVersion) -> Path:
    return root / "docs" / "release" / f"{target.tag()}.md"


def has_documented_corrective_release(root: Path, target: StableVersion) -> bool:
    path = corrective_release_note_path(root, target)
    if not path.is_file():
        return False
    text = path.read_text(encoding="utf-8")
    required_tokens = (
        target.tag(),
        "corrective release",
        "KUC_RELEASE_ALLOW_VERSION_LINE_OVERRIDE=1",
    )
    return all(token in text for token in required_tokens)


def verify(target: StableVersion, latest: StableVersion | None, root: Path) -> int:
    if os.environ.get("KUC_RELEASE_ALLOW_VERSION_LINE_OVERRIDE") == "1":
        print("Release target sanity check override is enabled.")
        return 0
    if latest is None:
        print(f"No previous stable release tag found; accepting {target.tag()}.")
        return 0
    if target <= latest:
        return fail(f"{target.tag()} is not newer than latest stable release {latest.tag()}.")
    if has_documented_corrective_release(root, target):
        print(
            "Release target sanity check documented corrective release "
            f"is enabled: {corrective_release_note_path(root, target)}."
        )
        return 0
    if target.major == latest.major and target.minor == latest.minor:
        expected = StableVersion(latest.major, latest.minor, latest.patch + 1)
        if target == expected:
            print(f"Release target sanity check passed: {latest.tag()} -> {target.tag()}.")
            return 0
        return fail(
            f"patch releases must be consecutive: expected {expected.tag()} after {latest.tag()}, "
            f"got {target.tag()}."
        )
    if target.major == latest.major and target.minor == latest.minor + 1:
        expected = StableVersion(latest.major, latest.minor + 1, 0)
        if target == expected:
            print(f"Release target sanity check passed: {latest.tag()} -> {target.tag()}.")
            return 0
        return fail(
            f"a new minor line must start at {expected.tag()} after {latest.tag()}, "
            f"got {target.tag()}."
        )
    if target.major == latest.major + 1:
        expected = StableVersion(latest.major + 1, 0, 0)
        if target == expected:
            print(f"Release target sanity check passed: {latest.tag()} -> {target.tag()}.")
            return 0
        return fail(
            f"a new major line must start at {expected.tag()} after {latest.tag()}, "
            f"got {target.tag()}."
        )
    return fail(f"{target.tag()} skips over latest stable release {latest.tag()}.")


def main() -> int:
    args = parse_args()
    try:
        target = StableVersion.parse(args.target_version)
        latest = latest_stable_version(target, args)
        return verify(target, latest, Path(args.release_notes_root))
    except (RuntimeError, ValueError) as release_error:
        print(f"Release target sanity check failed: {release_error}", file=sys.stderr)
        return 1
