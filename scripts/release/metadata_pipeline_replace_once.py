from __future__ import annotations
import hashlib
from pathlib import Path
import re
import subprocess
from metadata_pipeline_context import LOCK_PACKAGES
from metadata_pipeline_load_module import load_module


def replace_once(data: bytes, pattern: bytes, replacement: bytes, label: str) -> bytes:
    value, count = re.subn(pattern, replacement, data, flags=re.MULTILINE | re.DOTALL)
    if count != 1:
        raise ValueError(f"cannot normalize exactly one approved version cell: {label}")
    return value


def normalized_blob(path: str, data: bytes) -> bytes:
    token = b"__KUC_METADATA_VERSION__"
    if path == "Cargo.toml":
        data = replace_once(data, rb'(^\[workspace\.package\]\s*\n(?:(?!^\[).)*?^\s*version\s*=\s*")[^"]+(")', rb'\1' + token + rb'\2', "workspace.package.version")
        return replace_once(data, rb'(^\s*katana-ui-core\s*=\s*\{[^\r\n}]*?\bversion\s*=\s*")[^"]+(")', rb'\1' + token + rb'\2', "workspace dependency version")
    if path == "Cargo.lock":
        for package in LOCK_PACKAGES:
            encoded = package.encode("ascii")
            pattern = rb'(^\[\[package\]\]\s*\n(?:(?!^\[\[package\]\]).)*?^\s*name\s*=\s*"' + re.escape(encoded) + rb'"\s*\n(?:(?!^\[\[package\]\]).)*?^\s*version\s*=\s*")[^"]+(")'
            data = replace_once(data, pattern, rb'\1' + token + rb'\2', package)
    return data


def batch_blob_contents(repo: Path, object_ids: list[str]) -> dict[str, bytes]:
    """Read immutable blobs in one Git process while preserving exact bytes."""
    if not object_ids:
        return {}
    result = subprocess.run(
        ("git", "--no-replace-objects", "-C", str(repo), "cat-file", "--batch"),
        input=("\n".join(object_ids) + "\n").encode("ascii"),
        capture_output=True,
        check=True,
    )
    output = result.stdout
    offset = 0
    blobs: dict[str, bytes] = {}
    for object_id in object_ids:
        header_end = output.find(b"\n", offset)
        if header_end < 0:
            raise ValueError("Git batch blob response is truncated")
        header = output[offset:header_end].split()
        offset = header_end + 1
        if len(header) != 3 or header[0].decode("ascii") != object_id or header[1] != b"blob":
            raise ValueError("Git batch blob response is not the requested blob")
        try:
            size = int(header[2])
        except ValueError as error:
            raise ValueError("Git batch blob response has an invalid size") from error
        end = offset + size
        if end >= len(output) or output[end:end + 1] != b"\n":
            raise ValueError("Git batch blob response is truncated")
        blobs[object_id] = output[offset:end]
        offset = end + 1
    if offset != len(output):
        raise ValueError("Git batch blob response has trailing data")
    return blobs


def semantic_digest(repo: Path, revision: str) -> str:
    evidence = load_module("metadata_evidence.py", "kuc_metadata_evidence")
    tree = evidence.tree_blobs(repo, revision)
    contents = batch_blob_contents(repo, [object_id for _, object_id in tree.values()])
    digest = hashlib.sha256()
    for path, (mode, object_id) in sorted(tree.items()):
        raw = contents[object_id]
        digest.update(path.encode("utf-8", "surrogateescape"))
        digest.update(b"\0")
        digest.update(mode.encode("ascii"))
        digest.update(b"\0")
        digest.update(normalized_blob(path, raw))
        digest.update(b"\0")
    return digest.hexdigest()


def checkout_version(repo: Path, revision: str) -> str:
    evidence = load_module("metadata_evidence.py", "kuc_metadata_evidence_version")
    manifest = evidence.load_toml(repo, revision, "Cargo.toml")
    values = [evidence.nested_string(manifest, path, "candidate Cargo.toml") for path in evidence.VERSION_PATHS]
    if len(set(values)) != 1 or evidence.SEMVER.fullmatch(values[0]) is None:
        raise ValueError("candidate Cargo.toml has no single stable workspace version")
    return values[0]


def parent_source_matches_base(repo: Path, source_sha: str, base_sha: str) -> bool:
    """Accept an exact merge tree or the metadata-only transition explicitly allowed."""
    if semantic_digest(repo, source_sha) != semantic_digest(repo, base_sha):
        return False
    evidence = load_module("metadata_evidence.py", "kuc_metadata_evidence_parent_tree")
    if evidence.tree_blobs(repo, source_sha) == evidence.tree_blobs(repo, base_sha):
        return True
    return not evidence.metadata_only_failures(repo, source_sha, base_sha)


def select_unique_parent_proof(
    proofs: tuple[tuple[dict[str, object], dict[str, object]], ...],
) -> tuple[dict[str, object], dict[str, object]]:
    if len(proofs) != 1:
        raise ValueError("exactly one independently verified parent full-gate proof is required")
    return proofs[0]
