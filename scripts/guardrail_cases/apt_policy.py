import os
import subprocess
import tempfile
import unittest
from pathlib import Path
from .fixtures import POSIX_APT_FIXTURE, write_text


class AptPolicyTest(unittest.TestCase):
    @POSIX_APT_FIXTURE
    def test_apt_installer_ignores_absent_azure_and_rejects_unsafe_config_root(self) -> None:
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
                "https://packages.example.test/ubuntu/\tpriority:1\n",
            )
            fake_timeout = fake_bin / "timeout"
            fake_sudo = fake_bin / "sudo"
            write_text(fake_timeout, '#!/usr/bin/env bash\nshift\nexec "$@"\n')
            write_text(
                fake_sudo,
                '#!/usr/bin/env bash\n'
                'if [ "$1" = apt-get ] && [ "${@: -1}" = update ] && [ ! -e "$KUC_FIRST_UPDATE_FAILED" ]; then\n'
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
            self.assertIn("found no Azure or EC2 mirror", result.stdout)
            self.assertEqual(
                mirror_list.read_text(encoding="utf-8"),
                "https://packages.example.test/ubuntu/\tpriority:1\n",
            )

            for unsafe_root in ("relative/path", "/"):
                with self.subTest(unsafe_root=unsafe_root):
                    unsafe_environment = environment.copy()
                    unsafe_environment["KUC_APT_CONFIG_ROOT"] = unsafe_root
                    rejected = subprocess.run(
                        ["bash", str(installer), "fonts-noto-cjk"],
                        check=False,
                        capture_output=True,
                        text=True,
                        env=unsafe_environment,
                    )
                    self.assertEqual(rejected.returncode, 2, rejected.stderr)
