from __future__ import annotations
import hashlib
import json
from pathlib import Path
import subprocess
from datetime import datetime, timezone
from verification_state_context import (
    CONFIGURATION_PIPELINE,
    DOCUMENTATION_PIPELINE,
    EXCLUDED_DIGEST_PATHS,
    EXCLUDED_DIGEST_PREFIXES,
    MANIFEST_EXCLUDED_PATHS,
    RECEIPT_RELATIVE,
)


def context_digest(context: object) -> str | None:
    if not isinstance(context, dict):
        return None
    try:
        encoded = json.dumps(context, sort_keys=True).encode()
    except (TypeError, ValueError):
        return None
    return hashlib.sha256(encoded).hexdigest()


def receipt_environment_matches_context(payload: dict[str, object]) -> bool:
    return payload.get("environment_digest") == context_digest(payload.get("local_context"))


def configuration_results_passed(results: object) -> bool:
    """Accept only the exact configured subprocess outcomes for this schema."""
    if not isinstance(results, list) or len(results) != len(CONFIGURATION_PIPELINE):
        return False
    return all(
        isinstance(result, dict)
        and result.get("name") == name
        and result.get("command") == ["python3", *arguments]
        and type(result.get("exit_code")) is int
        and result["exit_code"] == 0
        for result, (name, arguments) in zip(results, CONFIGURATION_PIPELINE, strict=True)
    )


def documentation_results_passed(results: object) -> bool:
    if not isinstance(results, list) or len(results) != len(DOCUMENTATION_PIPELINE):
        return False
    return all(
        isinstance(result, dict)
        and result.get("name") == name
        and result.get("command") == ["python3", *arguments]
        and type(result.get("exit_code")) is int
        and result["exit_code"] == 0
        for result, (name, arguments) in zip(results, DOCUMENTATION_PIPELINE, strict=True)
    )


def scoped_results_passed(results: object, targets: tuple[str, ...]) -> bool:
    return bool(isinstance(results, list) and len(results) == len(targets) and all(
        isinstance(result, dict) and result.get("name") == f"scoped:{target}"
        and result.get("command") == ["python3", target] and result.get("exit_code") == 0
        for result, target in zip(results, targets, strict=True)
    ))


def utc_now() -> str:
    return datetime.now(timezone.utc).replace(microsecond=0).isoformat().replace("+00:00", "Z")


def command_output(repo: Path, *command: str) -> str:
    return subprocess.run(command, cwd=repo, check=True, capture_output=True, text=True, encoding="utf-8").stdout


def reuse_staged_scoped_results(
    repo: Path, payload: dict[str, object], changed: list[str], targets: tuple[str, ...],
    environment: str,
) -> list[dict[str, object]] | None:
    """Reuse only a successful pre-commit run for the exact committed tree."""
    try:
        common = Path(command_output(repo, "git", "rev-parse", "--git-common-dir").strip())
        proof_path = (common if common.is_absolute() else repo / common) / "kuc-scoped-validation/staged-proof-v1.json"
        proof = json.loads(proof_path.read_text(encoding="utf-8"))
        proof_path.unlink()
        paths = sorted(command_output(repo, "git", "diff", "--name-only", "--no-renames", "HEAD^", "HEAD").splitlines())
        parent = command_output(repo, "git", "rev-parse", "HEAD^").strip()
        tree = command_output(repo, "git", "rev-parse", "HEAD^{tree}").strip()
        parent_receipt = json.loads(command_output(repo, "git", "show", f"HEAD^:{RECEIPT_RELATIVE}"))
        selected = proof.get("targets")
        results = proof.get("results")
        if (
            proof.get("schema_version") != 1 or proof.get("head") != parent
            or parent_receipt != payload or proof.get("staged_tree") != tree
            or proof.get("changed_paths") != paths or paths != changed
            or proof.get("environment_digest") != environment
            or proof.get("local_context") != payload.get("local_context")
            or context_digest(proof.get("local_context")) != environment
            or not isinstance(selected, list) or not isinstance(results, list)
            or len(selected) != len(results) or len(set(selected)) != len(selected)
            or any(not isinstance(name, str) for name in selected)
            or any(result != {"command": ["python3", name], "exit_code": 0} for name, result in zip(selected, results, strict=True))
            or not set(targets).issubset(selected)
        ):
            return None
        return [{"name": f"scoped:{target}", "command": ["python3", target], "exit_code": 0} for target in targets]
    except (OSError, ValueError, TypeError, KeyError, subprocess.CalledProcessError, json.JSONDecodeError):
        return None


def git_head(repo: Path) -> str:
    return command_output(repo, "git", "rev-parse", "HEAD").strip()


def worktree_clean(repo: Path) -> bool:
    return not command_output(repo, "git", "status", "--porcelain", "--untracked-files=all")


def relevant_path(relative: str) -> bool:
    """証跡の自己参照による指紋の循環を防ぎ、文書だけの変更で製品検査を繰り返さない。"""
    return relative not in EXCLUDED_DIGEST_PATHS and not relative.startswith(EXCLUDED_DIGEST_PREFIXES)


def input_digest(repo: Path) -> str:
    digest = hashlib.sha256()
    tracked = command_output(repo, "git", "ls-files", "-z").split("\0")
    for relative in sorted(path for path in tracked if path and relevant_path(path)):
        path = repo / relative
        digest.update(relative.encode("utf-8"))
        digest.update(b"\0")
        digest.update(path.read_bytes())
        digest.update(b"\0")
    return digest.hexdigest()


def tracked_input_manifest(repo: Path) -> dict[str, str]:
    """Hash every tracked input except the self-referential receipt."""
    tracked = command_output(repo, "git", "ls-files", "-z").split("\0")
    return {
        relative: hashlib.sha256((repo / relative).read_bytes()).hexdigest()
        for relative in sorted(
            path
            for path in tracked
            if path and path not in MANIFEST_EXCLUDED_PATHS
        )
    }


def workflow_reader_sources(repo: Path) -> frozenset[str]:
    """Find tracked script sources that declare a GitHub workflow path."""
    tracked = command_output(repo, "git", "ls-files", "-z").split("\0")
    return frozenset(
        path
        for path in tracked
        if path.startswith("scripts/")
        and b".github/workflows" in (repo / path).read_bytes()
    )
