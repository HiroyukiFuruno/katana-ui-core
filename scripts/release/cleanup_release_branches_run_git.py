from __future__ import annotations
import json
import subprocess
import sys
from pathlib import Path
from cleanup_release_branches_context import RELEASE_BRANCH_RE


def run_git(args: list[str], *, cwd: Path, check: bool = True) -> str:
    result = subprocess.run(
        ["git", *args],
        cwd=cwd,
        text=True,
        capture_output=True,
        check=False,
    )
    if check and result.returncode != 0:
        print(result.stdout, end="")
        print(result.stderr, end="", file=sys.stderr)
        raise RuntimeError(f"git {' '.join(args)} failed with status {result.returncode}")
    return result.stdout.strip()


def run_gh(args: list[str], *, cwd: Path, check: bool = True) -> str:
    cmd = ["gh", *args]
    result = subprocess.run(
        cmd,
        cwd=cwd,
        text=True,
        capture_output=True,
        check=False,
    )
    if check and result.returncode != 0:
        print(result.stdout, end="")
        print(result.stderr, end="", file=sys.stderr)
        raise RuntimeError(f"{' '.join(cmd)} failed with status {result.returncode}")
    return result.stdout.strip()


def default_branch(repo_root: Path) -> str:
    ref = run_git(
        ["symbolic-ref", "refs/remotes/origin/HEAD"],
        cwd=repo_root,
        check=False,
    )
    prefix = "refs/remotes/origin/"
    if ref.startswith(prefix):
        return ref.removeprefix(prefix)

    remote_head = run_git(
        ["ls-remote", "--symref", "origin", "HEAD"],
        cwd=repo_root,
    )
    remote_prefix = "ref: refs/heads/"
    for line in remote_head.splitlines():
        if line.startswith(remote_prefix) and line.endswith("\tHEAD"):
            return line.removeprefix(remote_prefix).removesuffix("\tHEAD")
    raise RuntimeError("origin HEAD does not identify a default branch")


def release_branches_local(repo_root: Path) -> set[str]:
    names = run_git(
        ["for-each-ref", "--format=%(refname:short)", "refs/heads/release/v*"],
        cwd=repo_root,
    )
    return {name for name in names.splitlines() if RELEASE_BRANCH_RE.fullmatch(name)}


def release_branches_remote(repo_root: Path) -> set[str]:
    names = run_git(
        ["for-each-ref", "--format=%(refname:short)", "refs/remotes/origin/release/v*"],
        cwd=repo_root,
    )
    return {
        name.removeprefix("origin/")
        for name in names.splitlines()
        if name.startswith("origin/") and RELEASE_BRANCH_RE.fullmatch(name.removeprefix("origin/"))
    }


def worktree_usage(repo_root: Path) -> dict[str, Path]:
    usage: dict[str, Path] = {}
    listing = run_git(["worktree", "list", "--porcelain"], cwd=repo_root).splitlines()
    current_path: Path | None = None
    for line in listing:
        if not line:
            current_path = None
            continue
        if line.startswith("worktree "):
            current_path = Path(line.split(" ", 1)[1])
        elif line.startswith("branch ") and current_path is not None:
            branch = line.removeprefix("branch ").strip()
            if branch.startswith("refs/heads/"):
                usage[branch.removeprefix("refs/heads/")] = current_path
    return usage


def is_merged(repo_root: Path, branch: str, base: str) -> bool:
    return (
        subprocess.run(
            ["git", "merge-base", "--is-ancestor", branch, base],
            cwd=repo_root,
            check=False,
        ).returncode
        == 0
    )


def github_pr_merged(
    repo_root: Path, branch: str, base: str, tip: str, repo: str | None
) -> bool:
    args = [
        "pr",
        "list",
        "--state",
        "merged",
        "--head",
        branch,
        "--base",
        base,
        "--json",
        "number,mergedAt,baseRefName,headRefOid",
    ]
    if repo:
        args.extend(["--repo", repo])
    try:
        matches = run_gh(args, cwd=repo_root)
        records = json.loads(matches)
    except (RuntimeError, ValueError, TypeError):
        return False
    if not isinstance(records, list):
        return False
    return any(
        isinstance(record, dict)
        and record.get("baseRefName") == base
        and record.get("mergedAt")
        and record.get("headRefOid") == tip
        for record in records
    )


def is_remote_merged(repo_root: Path, branch: str, base: str, repo: str | None) -> bool:
    tip = run_git(["rev-parse", f"origin/{branch}"], cwd=repo_root)
    return (
        subprocess.run(
            ["git", "merge-base", "--is-ancestor", f"origin/{branch}", f"origin/{base}"],
            cwd=repo_root,
            check=False,
        ).returncode
        == 0
    ) or github_pr_merged(repo_root, branch, base, tip, repo)
