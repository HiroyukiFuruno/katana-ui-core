from __future__ import annotations
import argparse
import json
import os
import re
import time
from dataclasses import dataclass
from pathlib import Path
from urllib import error, request


class NoStableReleaseError(RuntimeError):
    pass


@dataclass(frozen=True, order=True)
class StableVersion:
    major: int
    minor: int
    patch: int

    @classmethod
    def parse(cls, value: str) -> "StableVersion":
        match = re.fullmatch(r"v?(\d+)\.(\d+)\.(\d+)", value.strip())
        if match is None:
            raise ValueError(f"expected a stable version like v1.2.3, got {value!r}")
        return cls(*(int(group) for group in match.groups()))

    def tag(self) -> str:
        return f"v{self.major}.{self.minor}.{self.patch}"


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target-version", required=True, help="Release version such as v0.1.1")
    parser.add_argument("--latest-version", help="Override latest stable version for tests")
    parser.add_argument(
        "--release-notes-root",
        default=str(Path(__file__).resolve().parents[2]),
        help="Repository root used to find documented corrective release notes",
    )
    parser.add_argument(
        "--repo",
        default="HiroyukiFuruno/katana-ui-core",
        help="GitHub repository used to resolve published stable releases",
    )
    parser.add_argument(
        "--github-releases-json",
        help="Read a GitHub Releases API JSON fixture instead of calling GitHub",
    )
    parser.add_argument("--remote", default="origin", help="Git remote used when fetching tags")
    return parser.parse_args()


def github_request_headers() -> dict[str, str]:
    headers = {
        "Accept": "application/vnd.github+json",
        "X-GitHub-Api-Version": "2022-11-28",
        "User-Agent": "katana-ui-core-release-target-check",
    }
    token = os.environ.get("GITHUB_TOKEN") or os.environ.get("GH_TOKEN")
    if token:
        headers["Authorization"] = f"Bearer {token}"
    return headers


def github_api_request_json(url: str, args: argparse.Namespace) -> object:
    api_request = request.Request(url, headers=github_request_headers())
    for attempt in range(3):
        try:
            with request.urlopen(api_request, timeout=20) as response:
                payload = bytearray()
                while True:
                    chunk = response.read(8192)
                    if not chunk:
                        break
                    payload.extend(chunk)
                return json.loads(payload.decode("utf-8"))
        except error.HTTPError as release_error:
            if release_error.code == 404:
                raise NoStableReleaseError(
                    f"no stable GitHub Release is available for {args.repo}"
                ) from release_error
            if attempt < 2:
                time.sleep(2**attempt)
                continue
            raise RuntimeError(
                f"could not read latest stable GitHub Release from {args.repo}: {release_error}"
            ) from release_error
        except (error.URLError, json.JSONDecodeError, UnicodeDecodeError, OSError) as release_error:
            if attempt < 2:
                time.sleep(2**attempt)
                continue
            raise RuntimeError(
                f"could not read latest stable GitHub Release from {args.repo}: {release_error}"
            ) from release_error


def github_release_payload(args: argparse.Namespace) -> list[object]:
    if args.github_releases_json:
        payload = json.loads(Path(args.github_releases_json).read_text(encoding="utf-8"))
        if isinstance(payload, dict):
            return [payload]
        if not isinstance(payload, list):
            raise ValueError("GitHub Releases JSON fixture must be an object or array")
        return payload

    latest_payload = github_api_request_json(
        f"https://api.github.com/repos/{args.repo}/releases/latest", args
    )
    if not isinstance(latest_payload, dict):
        raise ValueError("GitHub latest release payload must be an object")
    return [latest_payload]


def stable_version_from_tag(tag_name: object) -> StableVersion | None:
    if not isinstance(tag_name, str):
        return None
    try:
        return StableVersion.parse(tag_name)
    except ValueError:
        return None


def github_stable_version_from_payload(payload: object, target: StableVersion) -> StableVersion | None:
    releases: list[StableVersion] = []
    if isinstance(payload, dict):
        payload = [payload]
    elif not isinstance(payload, list):
        raise ValueError("GitHub Releases payload must be an object or array")

    for release in payload:
        if not isinstance(release, dict):
            continue
        if release.get("draft") or release.get("prerelease"):
            continue
        version = stable_version_from_tag(release.get("tag_name"))
        if version is not None and version != target:
            releases.append(version)

    if not releases:
        return None
    return max(releases)
