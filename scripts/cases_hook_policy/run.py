import subprocess
import os
import shutil
from pathlib import Path
from .context import SOURCE_ROOT


def run(command: list[str], cwd: Path, input_text: str | None = None, env: dict[str, str] | None = None) -> subprocess.CompletedProcess[str]:
    current_env = os.environ.copy()
    current_env.pop("KUC_GUARDRAILS_SCOPE", None)
    if env:
        current_env.update(env)

    return subprocess.run(
        command,
        cwd=cwd,
        input=input_text,
        text=True,
        check=False,
        capture_output=True,
        env=current_env,
    )


def git(*args: str, cwd: Path, input_text: str | None = None, env: dict[str, str] | None = None) -> subprocess.CompletedProcess[str]:
    return run(["git", *args], cwd=cwd, input_text=input_text, env=env)


def write_text(path: Path, source: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(source, encoding="utf-8")


def install_hooks(repo: Path, evidence: str = "") -> dict[str, str]:
    shutil.copytree(SOURCE_ROOT / ".githooks", repo / ".githooks")
    shutil.copytree(SOURCE_ROOT / "scripts" / "hooks", repo / "scripts" / "hooks")
    for path in (repo / ".githooks").iterdir():
        path.chmod(0o755)
    for path in (repo / "scripts" / "hooks").iterdir():
        path.chmod(0o755)
    bin_dir = repo / "test-bin"
    bin_dir.mkdir()
    write_text(
        bin_dir / "gh",
        "#!/usr/bin/env bash\nprintf '%s\\n' \"${FAKE_ISSUE_EVIDENCE:-}\"\n",
    )
    (bin_dir / "gh").chmod(0o755)
    write_text(bin_dir / "just", "#!/usr/bin/env bash\nexit 0\n")
    (bin_dir / "just").chmod(0o755)
    return {
        "PATH": f"{bin_dir}:{os.environ['PATH']}",
        "FAKE_ISSUE_EVIDENCE": evidence,
    }


def prepare_scoped_hook_repo(repo: Path, branch: str, origin: str) -> tuple[dict[str, str], Path, str]:
    git("init", "-b", "master", cwd=repo)
    git("config", "user.name", "ci", cwd=repo)
    git("config", "user.email", "ci@example.com", cwd=repo)
    write_text(repo / "README.md", "base\n")
    write_text(repo / "ci" / "local-verification.json", "{}\n")
    git("add", ".", cwd=repo)
    git("commit", "-m", "initial commit", cwd=repo)
    base = git("rev-parse", "HEAD", cwd=repo).stdout.strip()
    git("remote", "add", "origin", origin, cwd=repo)
    git("update-ref", "refs/remotes/origin/master", base, cwd=repo)
    git("symbolic-ref", "refs/remotes/origin/HEAD", "refs/remotes/origin/master", cwd=repo)
    git("checkout", "-b", branch, cwd=repo)
    env = install_hooks(repo)
    write_text(repo / ".git" / "info" / "exclude", "test-bin/\nhook-scope\n__pycache__/\n")
    release = repo / "scripts" / "release"
    release.mkdir()
    for pattern in ("validation_scope*.py", "check_scoped_validation_*.py"):
        for source in (SOURCE_ROOT / "scripts/release").glob(pattern):
            shutil.copy(source, release)
    shutil.copy(SOURCE_ROOT / "scripts" / "release" / "check-scoped-validation.py", release)
    write_text(
        release / "verification_state.py",
        "import os\n"
        "from pathlib import Path\n"
        "RECEIPT_RELATIVE = Path('ci/local-verification.json')\n"
        "APPROVED_PIPELINE = ('local-verification-pipeline', ('rtk', 'proxy', 'just', 'local-verification-pipeline'))\n"
        "def tracked_input_manifest(repo):\n"
        "    return {}\n"
        "def refreshed_receipt_matches_full_gate(payload, manifest):\n"
        "    return os.environ.get('FAKE_STAGED_RECEIPT') == 'accepted'\n"
        "def context_matches(context, repo, require_context=True):\n"
        "    return os.environ.get('FAKE_CONTEXT', 'accepted') == 'accepted'\n"
        "def verify_local_receipt(repo, receipt, require_context=True):\n"
        "    mode = os.environ.get('FAKE_RECEIPT_MODE', 'failed')\n"
        "    return {'accepted': mode == 'accepted' and os.environ.get('FAKE_CONTEXT', 'accepted') == 'accepted', 'receipt_head_matches_checkout': False}\n"
        "def local_accepted(flags, require_context=True):\n"
        "    return flags['accepted']\n",
    )
    marker = repo / "hook-scope"
    write_text(
        repo / "test-bin" / "just",
        "#!/usr/bin/env bash\nif [[ \"${1:-}\" == --version ]]; then echo 'just 1.0.0'; exit 0; fi\nprintf '%s:%s\\n' \"${KUC_GUARDRAILS_SCOPE:-full}\" \"$*\" >> \"$HOOK_SCOPE_LOG\"\n",
    )
    system_git = shutil.which("git")
    assert system_git is not None
    write_text(
        repo / "test-bin" / "git",
        "#!/usr/bin/env bash\n"
        "if [[ \"$1\" == \"ls-remote\" ]]; then\n"
        "  printf '%s\\trefs/heads/master\\n' \"$FAKE_ORIGIN_MASTER\"\n"
        "  exit 0\n"
        "fi\n"
        f"exec {system_git} \"$@\"\n",
    )
    write_text(repo / "scripts" / "release" / "check-scoped-validation.py", "#!/usr/bin/env python3\nimport os\nimport sys\nfrom pathlib import Path\nPath(os.environ['HOOK_SCOPE_LOG']).write_text(sys.argv[1] + '\\n', encoding='utf-8')\n")
    (repo / "test-bin" / "just").chmod(0o755)
    (repo / "test-bin" / "git").chmod(0o755)
    git("add", ".githooks", "scripts", cwd=repo)
    git("commit", "-m", "hook fixture", cwd=repo)
    base = git("rev-parse", "HEAD", cwd=repo).stdout.strip()
    git("update-ref", "refs/remotes/origin/master", base, cwd=repo)
    return {**env, "HOOK_SCOPE_LOG": str(marker), "FAKE_ORIGIN_MASTER": base}, marker, base
