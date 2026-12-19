from __future__ import annotations
import argparse
import os
from dataclasses import dataclass
from pathlib import Path
from cleanup_release_branches_run_git import (
    github_pr_merged,
    is_merged,
    is_remote_merged,
    release_branches_local,
    release_branches_remote,
    run_gh,
    run_git,
    worktree_usage,
)


def is_branch_merged(repo_root: Path, branch: str, base: str, repo: str | None) -> bool:
    tip = run_git(["rev-parse", branch], cwd=repo_root)
    return is_merged(repo_root, branch, base) or github_pr_merged(
        repo_root, branch, base, tip, repo
    )


def worktree_is_clean(repo_root: Path, path: Path) -> bool:
    status = run_git(
        ["-C", str(path), "status", "--porcelain"],
        cwd=repo_root,
        check=False,
    )
    return status == ""


def verify_release_published(repo_root: Path, version: str, repo: str | None) -> None:
    args = ["release", "view", version]
    if repo:
        args.extend(["--repo", repo])
    run_gh(args, cwd=repo_root)


def release_tag(version: str) -> str:
    return version if version.startswith("v") else f"v{version}"


def ensure_default_ready(repo_root: Path, default: str) -> None:
    run_git(
        ["fetch", "--quiet", "--prune", "origin", "+refs/heads/*:refs/remotes/origin/*"],
        cwd=repo_root,
    )
    run_git(["switch", "--quiet", default], cwd=repo_root)
    run_git(["pull", "--ff-only", "origin", default], cwd=repo_root)


@dataclass
class BranchState:
    local: bool
    remote: bool
    in_use: bool
    clean: bool
    local_merged: bool
    remote_merged: bool


def collect_branch_states(repo_root: Path, default: str, repo: str | None) -> dict[str, BranchState]:
    local_release = release_branches_local(repo_root)
    remote_release = release_branches_remote(repo_root)
    used_worktrees = worktree_usage(repo_root)
    branches = sorted(local_release | remote_release)
    states: dict[str, BranchState] = {}

    for branch in branches:
        in_use = branch in used_worktrees
        local = branch in local_release
        remote = branch in remote_release
        clean = True
        if local:
            path = used_worktrees.get(branch)
            if path is not None:
                clean = worktree_is_clean(repo_root, path)
        local_merged = is_branch_merged(repo_root, branch, default, repo) if local else False
        remote_merged = is_remote_merged(repo_root, branch, default, repo) if remote else False
        states[branch] = BranchState(local, remote, in_use, clean, local_merged, remote_merged)
    return states


def evaluate_and_cleanup(
    repo_root: Path,
    default: str,
    states: dict[str, BranchState],
    *,
    remote: bool = False,
) -> int:
    failed = 0
    removed_any = False

    for branch in sorted(states):
        state = states[branch]
        reasons: list[str] = []
        if branch == default:
            reasons.append("default")

        merged_ok = (not state.local or state.local_merged) and (
            not remote or not state.remote or state.remote_merged
        )
        clean_ok = (not state.local) or state.clean
        if not merged_ok:
            reasons.append("unmerged")
        if not clean_ok:
            reasons.append("dirty")
        if state.in_use:
            reasons.append("in-use")

        if reasons:
            print(f"[cleanup] retain {branch}: {', '.join(reasons)}")
            failed += 1
            continue

        if state.local:
            run_git(["branch", "-d", branch], cwd=repo_root)
            removed_any = True
            print(f"[cleanup] deleted local branch {branch}")
        if remote and state.remote:
            run_git(["push", "origin", "--delete", branch], cwd=repo_root)
            removed_any = True
            print(f"[cleanup] deleted remote branch origin/{branch}")

    if removed_any:
        run_git(["worktree", "prune"], cwd=repo_root)
        print("[cleanup] worktree prune completed")

    return 1 if failed else 0


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--version", required=True)
    parser.add_argument(
        "--repo",
        default=os.environ.get("GITHUB_REPOSITORY"),
        help="Repository for `gh release view`, default from GITHUB_REPOSITORY",
    )
    parser.add_argument(
        "--remote",
        action="store_true",
        help="Also delete matching origin release branches after merge verification",
    )
    return parser.parse_args()
