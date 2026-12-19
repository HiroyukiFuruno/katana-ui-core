import os
import subprocess
import tempfile
import unittest
from pathlib import Path
from .fixtures import POSIX_APT_FIXTURE, write_text


class AptInstallerTest(unittest.TestCase):
    @POSIX_APT_FIXTURE
    def test_apt_installer_passes_bounded_acquire_options(self) -> None:
        root = Path(__file__).resolve().parents[2]
        installer = root / "scripts/ci/install-apt-packages.sh"

        with tempfile.TemporaryDirectory() as tmp:
            temp_root = Path(tmp)
            fake_bin = temp_root / "bin"
            fake_bin.mkdir()
            capture = temp_root / "apt-arguments.log"
            timeout_capture = temp_root / "timeout-arguments.log"
            fake_timeout = fake_bin / "timeout"
            fake_sudo = fake_bin / "sudo"
            write_text(
                fake_timeout,
                '#!/usr/bin/env bash\nprintf \'%s\\n\' "$1" >> "$KUC_TIMEOUT_ARGUMENTS"\n'
                'shift\nexec "$@"\n',
            )
            write_text(
                fake_sudo,
                '#!/usr/bin/env bash\nprintf \'%s\\n\' "$*" >> "$KUC_APT_ARGUMENTS"\n',
            )
            fake_timeout.chmod(0o755)
            fake_sudo.chmod(0o755)
            environment = os.environ.copy()
            environment.update(
                {
                    "PATH": f"{fake_bin}:{environment['PATH']}",
                    "KUC_APT_ARGUMENTS": str(capture),
                    "KUC_TIMEOUT_ARGUMENTS": str(timeout_capture),
                    "KUC_APT_TIMEOUT_SECONDS": "300",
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
            invocations = capture.read_text(encoding="utf-8").splitlines()
            self.assertEqual(len(invocations), 2, invocations)
            self.assertEqual(
                timeout_capture.read_text(encoding="utf-8").splitlines(),
                ["300", "300"],
            )
            for invocation in invocations:
                with self.subTest(invocation=invocation):
                    self.assertIn("-o Acquire::http::Timeout=30", invocation)
                    self.assertIn("-o Acquire::https::Timeout=30", invocation)
                    self.assertIn("-o Acquire::Retries=2", invocation)

    @POSIX_APT_FIXTURE
    def test_apt_installer_falls_back_from_azure_without_changing_other_sources(self) -> None:
        root = Path(__file__).resolve().parents[2]
        installer = root / "scripts/ci/install-apt-packages.sh"

        with tempfile.TemporaryDirectory() as tmp:
            temp_root = Path(tmp)
            fake_bin = temp_root / "bin"
            config_root = temp_root / "apt"
            fake_bin.mkdir()
            write_text(
                config_root / "apt-mirrors.txt",
                "http://azure.archive.ubuntu.com/ubuntu/\tpriority:1\n"
                "https://archive.ubuntu.com/ubuntu/\tpriority:2\n"
                "https://security.ubuntu.com/ubuntu/\tpriority:3\n",
            )
            write_text(
                config_root / "sources.list.d/ubuntu.sources",
                "Types: deb\nURIs: http://azure.archive.ubuntu.com/ubuntu/\n"
                "Suites: noble noble-updates\nComponents: main universe\n"
                "Signed-By: /usr/share/keyrings/ubuntu-archive-keyring.gpg\n",
            )
            write_text(
                config_root / "sources.list.d/vendor.sources",
                "Types: deb\nURIs: https://packages.example.test/ubuntu/\n"
                "Suites: stable\nComponents: main\n",
            )
            write_text(
                config_root / "sources.list",
                "deb https://azure.archive.ubuntu.com/ubuntu/ noble main\n",
            )
            fake_timeout = fake_bin / "timeout"
            fake_sudo = fake_bin / "sudo"
            write_text(
                fake_timeout,
                '#!/usr/bin/env bash\nshift\nexec "$@"\n',
            )
            write_text(
                fake_sudo,
                '#!/usr/bin/env bash\n'
                'if [ "$1" = perl ]; then exec "$@"; fi\n'
                'if [ "$1" = apt-get ] && [ "${@: -1}" = update ] && [ ! -e "$KUC_FIRST_UPDATE_FAILED" ]; then\n'
                '  touch "$KUC_FIRST_UPDATE_FAILED"\n'
                '  echo "simulated Azure mirror timeout" >&2\n'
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
            self.assertIn("prefers official Ubuntu HTTPS archives", result.stdout)
            self.assertEqual(
                (config_root / "apt-mirrors.txt").read_text(encoding="utf-8"),
                "https://archive.ubuntu.com/ubuntu/\tpriority:2\n"
                "https://security.ubuntu.com/ubuntu/\tpriority:3\n",
            )
            self.assertEqual(
                (config_root / "sources.list.d/ubuntu.sources").read_text(
                    encoding="utf-8"
                ),
                "Types: deb\nURIs: https://archive.ubuntu.com/ubuntu/\n"
                "Suites: noble noble-updates\nComponents: main universe\n"
                "Signed-By: /usr/share/keyrings/ubuntu-archive-keyring.gpg\n",
            )
            self.assertIn(
                "https://packages.example.test/ubuntu/",
                (config_root / "sources.list.d/vendor.sources").read_text(
                    encoding="utf-8"
                ),
            )
            self.assertEqual(
                (config_root / "sources.list").read_text(encoding="utf-8"),
                "deb https://archive.ubuntu.com/ubuntu/ noble main\n",
            )
