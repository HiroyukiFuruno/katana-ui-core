from __future__ import annotations
import argparse
import json
from pathlib import Path
import subprocess
import sys
import zipfile
from native_candidate_artifacts_candidate_metadata import (
    CandidateMetadata,
    _candidate_binary_names,
    _digest,
    _platform,
    _sha,
    create_candidate,
)
from native_candidate_artifacts_required_string import _required_string, verify_candidate


def repackage_candidate(repo: Path, candidate: Path, output: Path, merge_sha: str, manifest: dict[str, object]) -> Path:
    """Make the final OS archive without rebuilding, retaining candidate provenance."""
    repo, candidate, output = repo.resolve(), candidate.resolve(), output.resolve()
    merge_sha = _sha(merge_sha, "merge SHA")
    target_triple = _required_string(manifest, "target_triple")
    platform, architecture, _ = _platform(target_triple)
    names = _candidate_binary_names(target_triple)
    binary_hashes = {name: _digest((candidate / name).read_bytes()) for name in names}
    output.mkdir(parents=True, exist_ok=True)
    archive = output / f"kuc-native-ime-tools-v{_required_string(manifest, 'version')}-{platform}-{architecture}.zip"
    final_manifest = {
        "schema_version": 2,
        "version": _required_string(manifest, "version"),
        "revision": merge_sha,
        "platform": platform,
        "architecture": architecture,
        "target_triple": target_triple,
        "native_ime_measured": False,
        "binary_sha256": binary_hashes,
        "build_provenance": {
            key: manifest[key]
            for key in ("repository", "pr_number", "pr_head_sha", "tested_sha", "tested_tree", "run_id", "runner", "image_os", "image_version", "rustc_version", "cargo_version", "cargo_toml_sha256", "cargo_lock_sha256")
        },
    }
    with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as package:
        for name in names:
            if platform == "windows":
                package.write(candidate / name, name)
            else:
                # upload/download-artifact can normalize files to 0644.  Native
                # Unix tools must remain directly executable after extraction.
                entry = zipfile.ZipInfo(name)
                entry.create_system = 3
                entry.compress_type = zipfile.ZIP_DEFLATED
                entry.external_attr = (0o100755 << 16)
                package.writestr(entry, (candidate / name).read_bytes())
        package.writestr("manifest.json", json.dumps(final_manifest, indent=2, sort_keys=True) + "\n")
        package.write(repo / "docs/native-ime-evidence.md", "README.md")
    return archive


def _parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    create = sub.add_parser("create")
    create.add_argument("--repo", type=Path, required=True)
    create.add_argument("--binary-dir", type=Path, required=True)
    create.add_argument("--output", type=Path, required=True)
    for name in ("repository", "pr-head-sha", "tested-sha", "run-id", "runner", "image-os", "image-version", "target-triple", "rustc-version", "cargo-version"):
        create.add_argument(f"--{name}", required=True)
    create.add_argument("--pr-number", type=int, required=True)
    repackage = sub.add_parser("repackage")
    verify = sub.add_parser("verify")
    for action in (verify, repackage):
        action.add_argument("--repo", type=Path, required=True)
        action.add_argument("--candidate", type=Path, required=True)
        action.add_argument("--merge-sha", required=True)
        action.add_argument("--repository", required=True)
        action.add_argument("--pr-number", type=int, required=True)
    repackage.add_argument("--output", type=Path, required=True)
    return parser


def main(argv: list[str] | None = None) -> int:
    args = _parser().parse_args(argv)
    try:
        if args.command == "create":
            metadata = CandidateMetadata(
                repository=args.repository, pr_number=args.pr_number, pr_head_sha=args.pr_head_sha,
                tested_sha=args.tested_sha, run_id=args.run_id, runner=args.runner,
                image_os=args.image_os, image_version=args.image_version, target_triple=args.target_triple,
                rustc_version=args.rustc_version, cargo_version=args.cargo_version,
            )
            print(create_candidate(args.repo, args.binary_dir, args.output, metadata))
            return 0
        manifest = verify_candidate(args.repo, args.candidate, args.merge_sha, args.repository, args.pr_number)
        if args.command == "repackage":
            print(repackage_candidate(args.repo, args.candidate, args.output, args.merge_sha, manifest))
        else:
            print(json.dumps(manifest, sort_keys=True))
        return 0
    except (OSError, ValueError, subprocess.CalledProcessError, json.JSONDecodeError) as error:
        print(f"native candidate artifact verification failed: {error}", file=sys.stderr)
        return 1
