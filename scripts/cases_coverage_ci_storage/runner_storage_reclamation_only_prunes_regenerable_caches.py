from __future__ import annotations
import os
import re
from pathlib import Path
from coverage_source import strict_source
import shlex
import shutil
import subprocess
import tempfile
from unittest.mock import patch
from .context import ANDROID, RELEASE_PREFLIGHT, REPO, RUNNER_STORAGE, STRICT_COVERAGE


class RunnerStorageReclamationOnlyPrunesRegenerableCachesMethods:
    def test_runner_storage_reclamation_only_prunes_regenerable_caches(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            fake_bin = root / "bin"
            fake_bin.mkdir()
            calls = root / "calls"
            docker = fake_bin / "docker"
            docker.write_text(f"#!/bin/sh\nprintf '%s\\n' \"$*\" >> {shlex.quote(str(calls))}\n")
            docker.chmod(0o755)
            df = fake_bin / "df"
            df.write_text("#!/bin/sh\necho 'Filesystem 1024-blocks Used Available Capacity Mounted'\necho '/dev 200000000 100000000 100000000 50% /'\n")
            df.chmod(0o755)
            fake_python = fake_bin / "python3"
            fake_python.write_text(f"#!/bin/sh\nprintf 'python3 %s\\n' \"$*\" >> {shlex.quote(str(calls))}\n")
            fake_python.chmod(0o755)
            sudo = fake_bin / "sudo"
            sudo.write_text(
                f"#!/bin/sh\n"
                f"if [ \"$1\" = -n ]; then exit 0; fi\n"
                f"printf 'sudo %s\\n' \"$*\" >> {shlex.quote(str(calls))}\n",
            )
            sudo.chmod(0o755)
            environment = dict(os.environ)
            environment.update({
                "PATH": f"{fake_bin}:{environment['PATH']}",
                "GITHUB_ACTIONS": "true",
                "RUNNER_ENVIRONMENT": "github-hosted",
                "RUNNER_OS": "Linux",
            })
            result = subprocess.run(
                ["bash", str(RUNNER_STORAGE), str(root)],
                env=environment,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            recorded = calls.read_text()
            self.assertIn("reclaim-github-runner-android-sdk.py", recorded)
            self.assertIn("builder prune --all --force", recorded)
            self.assertIn("sudo apt-get clean", recorded)
            self.assertIn("reclaimed_kib=", result.stdout)
            self.assertIn("host_floor_gib=80", result.stdout)
            self.assertIn("container_floor_gib=80", result.stdout)
            self.assertIn("phase_headroom_gib=8", result.stdout)
            environment["KUC_COVERAGE_MIN_FREE_GIB"] = "95"
            insufficient = subprocess.run(
                ["bash", str(RUNNER_STORAGE), str(root)],
                env=environment,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(insufficient.returncode, 75)
            environment["KUC_COVERAGE_MIN_FREE_GIB"] = "80"
            environment["KUC_COVERAGE_HOST_MIN_FREE_GIB"] = "95"
            host_floor_insufficient = subprocess.run(
                ["bash", str(RUNNER_STORAGE), str(root)],
                env=environment,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(host_floor_insufficient.returncode, 75)

    def test_runner_storage_reclamation_is_not_a_local_cleanup_entrypoint(self) -> None:
        result = subprocess.run(
            ["bash", str(RUNNER_STORAGE), str(REPO / ".codex")],
            env={**os.environ, "GITHUB_ACTIONS": "false"},
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(result.returncode, 1)
        self.assertIn("GitHub-hosted CI", result.stderr)

    def test_strict_coverage_does_not_restore_host_target(self) -> None:
        workflow = RELEASE_PREFLIGHT.read_text(encoding="utf-8")
        remaining = workflow.split("\n  strict-coverage:\n", 1)[1]
        job = re.split(r"(?m)^  [\w-]+:", remaining, maxsplit=1)[0]
        self.assertIn("- name: Strict coverage check", job)
        self.assertNotIn("swatinem/rust-cache@", job.lower())
        self.assertNotIn("actions/cache", job.lower())

    def test_runner_storage_reclamation_precedes_strict_coverage(self) -> None:
        workflow = RELEASE_PREFLIGHT.read_text(encoding="utf-8")
        reclaim = workflow.index("reclaim-coverage-runner-storage.sh")
        strict = workflow.index("- name: Strict coverage check")
        self.assertLess(reclaim, strict)

    def test_android_sdk_fixture_is_reclaimed_only_when_workflow_does_not_use_android(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            sdk = root / "android-sdk"
            (sdk / "platforms").mkdir(parents=True)
            (sdk / "platforms" / "placeholder.bin").write_bytes(b"regenerable")
            def remove_fixture(command, **_kwargs):
                shutil.rmtree(sdk)
                return subprocess.CompletedProcess(command, 0, "", "")

            with patch.dict(os.environ, {"RUNNER_ENVIRONMENT": "github-hosted", "RUNNER_OS": "Linux"}):
                result = ANDROID.reclaim(root, sdk, run_command=remove_fixture)
            self.assertEqual(result, 0)
            self.assertFalse(sdk.exists())

    def test_android_sdk_fixture_is_preserved_when_workflow_references_android(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            sdk = root / "android-sdk"
            sdk.mkdir()
            (sdk / "keep.bin").write_bytes(b"keep")
            workflows = root / ".github" / "workflows"
            workflows.mkdir(parents=True)
            (workflows / "release-preflight.yml").write_text(
                "jobs:\n  strict-coverage:\n    env:\n      ANDROID_HOME: /usr/local/lib/android\n  other:\n    run: true\n",
            )
            with patch.dict(os.environ, {"RUNNER_ENVIRONMENT": "github-hosted", "RUNNER_OS": "Linux"}):
                result = ANDROID.reclaim(root, sdk, run_command=subprocess.run)
            self.assertEqual(result, 75)
            self.assertTrue((sdk / "keep.bin").exists())

    def test_native_coverage_uses_the_admitted_build_job_count(self) -> None:
        source = strict_source(STRICT_COVERAGE)
        assignment = 'export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"'
        self.assertLess(source.index(assignment), source.index("resource_admission.py"))
        self.assertIn('--jobs "${CARGO_BUILD_JOBS}"', source)
        for requested, expected in ((None, "2"), ("8", "8")):
            environment = dict(os.environ)
            environment.pop("CARGO_BUILD_JOBS", None)
            if requested is not None:
                environment["CARGO_BUILD_JOBS"] = requested
            result = subprocess.run(
                ["bash", "-c", assignment + "; printenv CARGO_BUILD_JOBS"],
                env=environment, text=True, capture_output=True, check=True,
            )
            self.assertEqual(result.stdout.strip(), expected)
