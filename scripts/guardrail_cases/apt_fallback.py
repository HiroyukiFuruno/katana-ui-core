import os
import subprocess
import tempfile
import unittest
from pathlib import Path
from .fixtures import POSIX_APT_FIXTURE, write_text


class AptFallbackTest(unittest.TestCase):
    @POSIX_APT_FIXTURE
    def test_apt_installer_keeps_mirrorlist_usable_without_an_existing_https_entry(self) -> None:
        root = Path(__file__).resolve().parents[2]
        installer = root / "scripts/ci/install-apt-packages.sh"

        with tempfile.TemporaryDirectory() as tmp:
            temp_root = Path(tmp)
            fake_bin = temp_root / "bin"
            config_root = temp_root / "apt"
            fake_bin.mkdir()
            mirror_list = config_root / "apt-mirrors.txt"
            write_text(
                mirror_list,
                "http://azure.archive.ubuntu.com/ubuntu/\tpriority:1\n",
            )
            fake_timeout = fake_bin / "timeout"
            fake_sudo = fake_bin / "sudo"
            write_text(fake_timeout, '#!/usr/bin/env bash\nshift\nexec "$@"\n')
            write_text(
                fake_sudo,
                '#!/usr/bin/env bash\n'
                'if [ "$1" = perl ]; then exec "$@"; fi\n'
                'if [ "$1" = apt-get ] && [[ " $* " == *" update "* ]] && [ ! -e "$KUC_FIRST_UPDATE_FAILED" ]; then\n'
                '  touch "$KUC_FIRST_UPDATE_FAILED"\n'
                '  exit 1\n'
                'fi\n',
            )
            fake_timeout.chmod(0o755)
            fake_sudo.chmod(0o755)
            environment = os.environ.copy()
            environment.update(
                {
                    "PATH": f"{fake_bin}:{environment['PATH']}",
                    "KUC_APT_CONFIG_ROOT": str(config_root),
                    "KUC_FIRST_UPDATE_FAILED": str(temp_root / "first-update-failed"),
                    "RUNNER_TEMP": tmp,
                }
            )

            result = subprocess.run(
                ["bash", str(installer), "fonts-noto-cjk"],
                check=False,
                capture_output=True,
                text=True,
                env=environment,
            )

            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(
                mirror_list.read_text(encoding="utf-8"),
                "https://archive.ubuntu.com/ubuntu/\tpriority:1\n",
            )

    @POSIX_APT_FIXTURE
    def test_apt_installer_falls_back_from_ec2_download_timeout(self) -> None:
        installer = Path(__file__).resolve().parents[2] / "scripts/ci/install-apt-packages.sh"
        for official in (False, True):
            with self.subTest(official=official), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                fake_bin, config_root = root / "bin", root / "apt"
                fake_bin.mkdir()
                cloud = "http://us-east-1.ec2.archive.ubuntu.com/ubuntu/"
                archive = "https://archive.ubuntu.com/ubuntu/"
                vendor = "https://packages.example.test/ubuntu/"
                mirror = config_root / "apt-mirrors.txt"
                official_line = f"{archive}\tpriority:2\n" if official else ""
                write_text(mirror, f"{cloud}\tpriority:1\n" + official_line + vendor + "\n")
                sources = config_root / "sources.list.d/ubuntu.sources"
                key = "Signed-By: /usr/share/keyrings/ubuntu-archive-keyring.gpg\n"
                write_text(sources, f"Types: deb\nURIs: {cloud}\nSuites: noble\n" + key)
                third_party = config_root / "sources.list.d/vendor.sources"
                write_text(third_party, vendor + "\n")
                write_text(config_root / "sources.list", f"deb {cloud} noble main\n")
                write_text(fake_bin / "timeout", '#!/usr/bin/env bash\nshift\nexec "$@"\n')
                write_text(
                    fake_bin / "sudo",
                    '#!/usr/bin/env bash\n'
                    'if [ "$1" = perl ]; then exec "$@"; fi\n'
                    'if [[ " $* " == *" install "* ]] && [ ! -e "$KUC_FIRST_INSTALL_FAILED" ]; then\n'
                    '  touch "$KUC_FIRST_INSTALL_FAILED"\n'
                    '  exit 124\n'
                    'fi\n',
                )
                for tool in fake_bin.iterdir():
                    tool.chmod(0o755)
                environment = {
                    **os.environ,
                    "PATH": f"{fake_bin}:{os.environ['PATH']}",
                    "KUC_APT_CONFIG_ROOT": str(config_root),
                    "KUC_FIRST_INSTALL_FAILED": str(root / "first-install-failed"),
                    "RUNNER_TEMP": tmp,
                }
                result = subprocess.run(
                    ["bash", str(installer), "fonts-noto-cjk"],
                    check=False, capture_output=True, text=True, env=environment,
                )
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                self.assertIn("failed (exit=124)", result.stdout)
                self.assertIn("prefers official Ubuntu HTTPS archives", result.stdout)
                expected = official_line if official else f"{archive}\tpriority:1\n"
                self.assertEqual(mirror.read_text(), expected + vendor + "\n")
                self.assertEqual(sources.read_text(), f"Types: deb\nURIs: {archive}\nSuites: noble\n" + key)
                self.assertEqual(third_party.read_text(), vendor + "\n")
                self.assertEqual((config_root / "sources.list").read_text(), f"deb {archive} noble main\n")
