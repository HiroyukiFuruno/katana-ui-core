from __future__ import annotations
from pathlib import Path
from cleanup_release_branches_is_branch_merged import (
    collect_branch_states,
    ensure_default_ready,
    evaluate_and_cleanup,
    parse_args,
    release_tag,
    verify_release_published,
)
from cleanup_release_branches_run_git import default_branch


def main() -> int:
    args = parse_args()
    repo_root = Path.cwd()
    version = release_tag(args.version)

    print(f"[cleanup] release target: {version}")
    verify_release_published(repo_root, version, args.repo)

    default = default_branch(repo_root)
    print(f"[cleanup] default branch detected: {default}")
    ensure_default_ready(repo_root, default)
    states = collect_branch_states(repo_root, default, args.repo)
    print(f"[cleanup] candidates: {', '.join(sorted(states)) or 'none'}")
    return evaluate_and_cleanup(repo_root, default, states, remote=args.remote)
