from pathlib import Path
import sys
import tempfile
from .context import ROOT


def test_windows_resolves_git_bash_instead_of_wsl():
    sys.path.insert(0, str(ROOT / "scripts/maintenance"))
    from cargo_guard import resolve_windows_command

    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        git_bash = root / "Git/bin/bash.exe"
        git_bash.parent.mkdir(parents=True)
        git_bash.touch()
        environment = {"PROGRAMFILES": str(root)}
        wsl = r"C:\Windows\System32\bash.exe"
        assert resolve_windows_command(["bash", "script.sh", "arg"], environment, None, wsl) == [str(git_bash), "script.sh", "arg"]
        assert resolve_windows_command(["cargo", "check"], environment, None, wsl) == ["cargo", "check"]
        explicit = r"C:\Custom\bash.exe"
        assert resolve_windows_command([explicit, "script.sh"], environment, None, wsl) == [explicit, "script.sh"]
        git_bash.unlink()
        custom = r"D:\Tools\bash.exe"
        assert resolve_windows_command(["bash", "script.sh"], environment, None, custom) == [custom, "script.sh"]
        try:
            resolve_windows_command(["bash", "script.sh"], environment, None, wsl)
        except FileNotFoundError as error:
            assert "non-WSL bash" in str(error)
        else:
            raise AssertionError("WSL alias must not be used as a Git Bash substitute")
