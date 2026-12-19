#!/usr/bin/env python3
from __future__ import annotations
import sys
from pathlib import Path

module_dir = str(Path(__file__).resolve().parent)
if module_dir not in sys.path:
    sys.path.insert(0, module_dir)

from cleanup_release_branches_context import RELEASE_BRANCH_RE
from cleanup_release_branches_is_branch_merged import (
    BranchState,
    collect_branch_states,
    ensure_default_ready,
    evaluate_and_cleanup,
    is_branch_merged,
    parse_args,
    release_tag,
    verify_release_published,
    worktree_is_clean,
)
from cleanup_release_branches_main import main
from cleanup_release_branches_run_git import (
    default_branch,
    github_pr_merged,
    is_merged,
    is_remote_merged,
    release_branches_local,
    release_branches_remote,
    run_gh,
    run_git,
    worktree_usage,
)


if __name__ == "__main__":
    raise SystemExit(main())
