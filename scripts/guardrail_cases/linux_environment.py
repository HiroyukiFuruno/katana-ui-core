import os
import subprocess
import tempfile
import unittest
from pathlib import Path
from .fixtures import POSIX_APT_FIXTURE, write_text


class LinuxEnvironmentTest(unittest.TestCase):
    def test_linux_workflows_share_bounded_headless_display_install(self) -> None:
        root = Path(__file__).resolve().parents[2]
        installer = root / "scripts/ci/install-headless-display.sh"
        installer_source = installer.read_text(encoding="utf-8")
        apt_installer = root / "scripts/ci/install-apt-packages.sh"
        apt_installer_source = apt_installer.read_text(encoding="utf-8")

        self.assertIn('bash "${script_dir}/install-apt-packages.sh"', installer_source)
        self.assertIn('case "${1:-}"', installer_source)
        self.assertIn("--with-ffmpeg", installer_source)
        self.assertIn("packages+=(ffmpeg)", installer_source)
        self.assertIn("readonly max_attempts=3", apt_installer_source)
        self.assertIn(
            'readonly apt_timeout_seconds="${KUC_APT_TIMEOUT_SECONDS:-${default_apt_timeout_seconds}}"',
            apt_installer_source,
        )
        self.assertIn(
            'timeout "${apt_timeout_seconds}" sudo apt-get "${apt_acquire_options[@]}" update',
            apt_installer_source,
        )
        self.assertIn("readonly apt_acquire_timeout_seconds=30", apt_installer_source)
        self.assertIn("readonly apt_acquire_retries=2", apt_installer_source)
        self.assertIn("tail -n 200", apt_installer_source)
        self.assertIn("failed after ${max_attempts} attempts", apt_installer_source)

        for workflow_name, runner_selectors in (
            ("test-and-build.yml", ("os: [macos-latest, ubuntu-24.04, windows-latest]",)),
            ("native-ime-contract.yml", ("os: [macos-latest, ubuntu-24.04, windows-latest]",)),
            ("release-preflight.yml", ("runs-on: ubuntu-24.04",)),
            (
                "release.yml",
                ("runs-on: ubuntu-24.04", "os: [macos-latest, ubuntu-24.04, windows-latest]"),
            ),
        ):
            with self.subTest(workflow=workflow_name):
                source = (root / ".github/workflows" / workflow_name).read_text(
                    encoding="utf-8"
                )
                installer = (
                    "bash recovery-tools/scripts/ci/install-headless-display.sh"
                    if workflow_name == "release.yml"
                    else "bash scripts/ci/install-headless-display.sh"
                )
                self.assertIn(installer, source)
                self.assertNotIn("sudo apt-get update", source)
                self.assertNotIn("ubuntu-latest", source)
                for selector in runner_selectors:
                    self.assertIn(selector, source)

    @POSIX_APT_FIXTURE
    def test_headless_display_optional_ffmpeg_uses_one_installer_and_keeps_standalone_mode(self) -> None:
        root = Path(__file__).resolve().parents[2]
        source_script = root / "scripts/ci/install-headless-display.sh"
        with tempfile.TemporaryDirectory() as tmp:
            temp_root = Path(tmp)
            script_dir = temp_root / "scripts" / "ci"
            script_dir.mkdir(parents=True)
            script = script_dir / source_script.name
            script.write_text(source_script.read_text(encoding="utf-8"), encoding="utf-8")
            script.chmod(0o755)
            arguments = temp_root / "apt-arguments.log"
            installer = script_dir / "install-apt-packages.sh"
            write_text(
                installer,
                "#!/usr/bin/env bash\nprintf '%s\\n' \"$*\" >> \"$KUC_APT_ARGUMENTS\"\n",
            )
            installer.chmod(0o755)
            fake_bin = temp_root / "bin"
            fake_bin.mkdir()
            sha256sum = fake_bin / "sha256sum"
            write_text(
                sha256sum,
                "#!/usr/bin/env bash\n"
                "case \"$1\" in\n"
                "  *NotoColorEmoji.ttf) echo '93cdc4ee9aa40e2afceecc63da0ca05ec7aab4bec991ece51a6b52389f48a477  '$1 ;;\n"
                "  *NotoSansMono-Regular.ttf) echo '6b692c4b6d15ccf59f1c1fe8d11cb8a92f51960f3e9f1f523781755a3af7e29f  '$1 ;;\n"
                "  *) exit 1 ;;\n"
                "esac\n",
            )
            sha256sum.chmod(0o755)
            environment = os.environ.copy()
            environment.update(
                PATH=f"{fake_bin}:{environment['PATH']}",
                KUC_APT_ARGUMENTS=str(arguments),
            )

            plain = subprocess.run(["bash", str(script)], env=environment, capture_output=True, text=True)
            combined = subprocess.run(["bash", str(script), "--with-ffmpeg"], env=environment, capture_output=True, text=True)

            self.assertEqual(plain.returncode, 0, plain.stderr)
            self.assertEqual(combined.returncode, 0, combined.stderr)
            calls = arguments.read_text(encoding="utf-8").splitlines()
            self.assertEqual(len(calls), 2)
            self.assertNotIn("ffmpeg", calls[0].split())
            self.assertIn("ffmpeg", calls[1].split())
