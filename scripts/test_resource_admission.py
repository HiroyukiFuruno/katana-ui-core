#!/usr/bin/env python3
"""全量検査の開始条件を実測値の代わりに境界値で検証する。"""

import sys
import os
import subprocess
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from io import StringIO
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).parent / "maintenance"))
from resource_admission import GIB, assess, linux_available_memory, linux_cgroup_directory, linux_hierarchy_available_memory
import resource_admission


class ResourceAdmissionTest(unittest.TestCase):
    def test_available_resources_are_admitted(self):
        self.assertEqual(assess(80 * GIB, 72 * GIB, 12 * GIB, 2), [])

    def test_disk_shortage_is_reported(self):
        self.assertIn("disk", assess(71 * GIB, 72 * GIB, 12 * GIB, 2)[0])

    def test_coverage_recorded_peak_has_headroom(self):
        self.assertTrue(assess(79 * GIB, 80 * GIB, 12 * GIB, 2))
        self.assertEqual(assess(80 * GIB, 80 * GIB, 12 * GIB, 2), [])

    def test_memory_shortage_depends_on_parallelism(self):
        self.assertEqual(assess(80 * GIB, 72 * GIB, 15 * GIB, 2), [])
        self.assertTrue(any("memory" in error for error in assess(80 * GIB, 72 * GIB, 15 * GIB, 8)))

    def test_cgroup_limit_is_not_confused_with_host_capacity(self):
        with tempfile.TemporaryDirectory() as directory:
            cgroup = Path(directory)
            (cgroup / "memory.max").write_text(str(8 * GIB))
            (cgroup / "memory.current").write_text(str(3 * GIB))
            self.assertEqual(linux_available_memory("MemAvailable: 20971520 kB\n", cgroup), 5 * GIB)
            (cgroup / "memory.stat").write_text(f"inactive_file {GIB}\n")
            self.assertEqual(linux_available_memory("MemAvailable: 20971520 kB\n", cgroup), 6 * GIB)

    def test_unknown_or_invalid_resource_measurements_fail_closed(self):
        self.assertTrue(assess(None, 72 * GIB, 12 * GIB, 2))
        self.assertTrue(assess(80 * GIB, 72 * GIB, None, 2))
        self.assertTrue(assess(80 * GIB, 72 * GIB, 12 * GIB, 0))

    def test_nested_cgroup_and_invalid_hierarchy(self):
        self.assertEqual(linux_cgroup_directory("0::/user.slice/session.scope\n"), Path("/sys/fs/cgroup/user.slice/session.scope"))
        self.assertIsNone(linux_cgroup_directory("0::/../escape\n"))
        self.assertIsNone(linux_cgroup_directory("2:memory:/legacy\n"))

    def test_cgroup_root_without_memory_max_preserves_nested_limits(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            child = root / "child"
            child.mkdir()
            (root / "memory.current").write_text(str(3 * GIB))
            (child / "memory.max").write_text(str(8 * GIB))
            (child / "memory.current").write_text(str(3 * GIB))
            meminfo = "MemAvailable: 20971520 kB\n"
            self.assertEqual(linux_hierarchy_available_memory(meminfo, child, root), 5 * GIB)
            self.assertEqual(linux_hierarchy_available_memory(meminfo, root, root), 20 * GIB)
            (child / "memory.current").unlink()
            self.assertIsNone(linux_hierarchy_available_memory(meminfo, child, root))

    def test_entrypoint_reports_shortage_and_preserves_existing_evidence(self):
        with tempfile.TemporaryDirectory() as directory:
            evidence = Path(directory) / "evidence"
            evidence.write_text("keep")
            stderr = StringIO()
            with patch.object(sys, "argv", ["admission", "--path", directory, "--jobs", "8", "--minimum-free-gib", "1"]), \
                    patch.object(resource_admission, "available_memory", return_value=15 * GIB), \
                    redirect_stderr(stderr), redirect_stdout(StringIO()):
                self.assertEqual(resource_admission.main(), 75)
            self.assertIn("memory", stderr.getvalue())
            self.assertIn("preserve active targets and evidence", stderr.getvalue())
            self.assertEqual(evidence.read_text(), "keep")

    @unittest.skipIf(os.name == "nt", "shell wrapper test requires bash")
    def test_build_wrapper_does_not_start_command_when_disk_is_insufficient(self):
        with tempfile.TemporaryDirectory() as directory:
            marker = Path(directory) / "child-ran"
            env = dict(os.environ, KUC_BUILD_MIN_FREE_GIB="1000000000")
            env.pop("CARGO_TARGET_DIR", None)
            result = subprocess.run(
                ["bash", "scripts/maintenance/run-resource-command.sh", directory, "2", sys.executable,
                 "-c", "from pathlib import Path; import sys; Path(sys.argv[1]).touch()", str(marker)],
                cwd=Path(__file__).resolve().parents[1], env=env, text=True, capture_output=True, check=False,
            )
            self.assertEqual(result.returncode, 75, result.stderr)
            self.assertIn("disk", result.stderr)
            self.assertFalse(marker.exists())

    @unittest.skipIf(os.name == "nt", "shell wrapper test requires bash")
    def test_build_wrapper_retries_admission_without_starting_early(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            counter = root / "counter"
            marker = root / "child-ran"
            admission = root / "admission"
            admission.write_text(
                '#!/bin/sh\nn=0\n[ ! -f "$KUC_TEST_COUNTER" ] || n=$(cat "$KUC_TEST_COUNTER")\n'
                'n=$((n + 1))\nprintf "%s" "$n" > "$KUC_TEST_COUNTER"\n'
                '[ "$n" -ge "$KUC_TEST_PASS_AT" ] || exit 75\n'
            )
            admission.chmod(0o755)
            env = dict(os.environ, PYTHON=str(admission), KUC_TEST_COUNTER=str(counter),
                       KUC_TEST_PASS_AT="3", KUC_RESOURCE_ADMISSION_ATTEMPTS="3",
                       KUC_RESOURCE_ADMISSION_RETRY_SECONDS="0")
            env.pop("CARGO_TARGET_DIR", None)
            command = ["bash", "scripts/maintenance/run-resource-command.sh", directory, "1",
                       sys.executable, "-c", "from pathlib import Path; import sys; Path(sys.argv[1]).touch()", str(marker)]
            result = subprocess.run(command, cwd=Path(__file__).resolve().parents[1], env=env, capture_output=True)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(counter.read_text(), "3")
            self.assertTrue(marker.exists())
            marker.unlink()
            counter.unlink()
            env["KUC_TEST_PASS_AT"] = "4"
            result = subprocess.run(command, cwd=Path(__file__).resolve().parents[1], env=env, capture_output=True)
            self.assertEqual(result.returncode, 75, result.stderr)
            self.assertEqual(counter.read_text(), "3")
            self.assertFalse(marker.exists())

    @unittest.skipIf(os.name == "nt", "shell wrapper test requires bash")
    def test_coverage_wrapper_refuses_before_docker_build(self):
        with tempfile.TemporaryDirectory() as directory:
            marker = Path(directory) / "docker-ran"
            docker = Path(directory) / "docker"
            docker.write_text("#!/bin/sh\ntouch \"$KUC_TEST_DOCKER_MARKER\"\n")
            docker.chmod(0o755)
            env = dict(os.environ, KUC_COVERAGE_HOST_MIN_FREE_GIB="1000000000", KUC_TEST_DOCKER_MARKER=str(marker))
            env["PATH"] = directory + os.pathsep + env["PATH"]
            result = subprocess.run(
                ["bash", "scripts/coverage/build-and-run.sh", "test-image", directory, "2", "2", "0"],
                cwd=Path(__file__).resolve().parents[1], env=env, text=True, capture_output=True, check=False,
            )
            self.assertEqual(result.returncode, 75, result.stderr)
            self.assertIn("disk", result.stderr)
            self.assertFalse(marker.exists())

    @unittest.skipIf(os.name == "nt", "shell wrapper test requires bash")
    def test_coverage_rejects_unavailable_docker_storage(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            marker = root / "docker-build-ran"
            (root / "uname").write_text("#!/bin/sh\necho Linux\n")
            (root / "python3").write_text("#!/bin/sh\nexit 0\n")
            (root / "docker").write_text(
                "#!/bin/sh\nif [ \"$1\" = info ]; then echo /nonexistent-kuc-docker-root; "
                "else touch \"$KUC_TEST_DOCKER_MARKER\"; fi\n"
            )
            (root / "uname").chmod(0o755)
            (root / "python3").chmod(0o755)
            (root / "docker").chmod(0o755)
            env = dict(os.environ, KUC_COVERAGE_HOST_MIN_FREE_GIB="1", KUC_TEST_DOCKER_MARKER=str(marker))
            env["PATH"] = directory + os.pathsep + env["PATH"]
            result = subprocess.run(
                ["bash", "scripts/coverage/build-and-run.sh", "test-image", directory, "1", "2", "0"],
                cwd=Path(__file__).resolve().parents[1], env=env, text=True, capture_output=True, check=False,
            )
            self.assertEqual(result.returncode, 75, result.stderr)
            self.assertIn("Docker storage path", result.stderr)
            self.assertFalse(marker.exists())


if __name__ == "__main__":
    unittest.main()
